// Central reactive store. Mirrors the Rust backend (events + snapshots) and
// runs the island's view state machine, ported from V.3:
//   compact ⇄ expanded (hover = peek, click = pin) → full / settings,
//   transient toast / alert with return view, confirm, quick-add, splash, exit.
import { api, on } from './ipc';
import type {
  Activity,
  Anchor,
  GoogleData,
  GoogleStatus,
  IslandInfo,
  Lang,
  ModuleId,
  Reminder,
  ReportMode,
  Settings,
  Size,
  SpeedTick,
  UsageReport,
  ViewName,
} from './types';
import {
  fmtCountdown,
  fmtDue,
  googleErrorText,
  translate,
  type I18nKey,
  type Params,
} from './i18n';
import { alertDurationMs, alive, byPriority, moduleOf, pickBubble, pickPrimary, popupKeyOf } from './activity';
import { COMPACT_MAX, COMPACT_MIN, VIEW_SIZES, fitWidth } from './sizes';
import { FONT_BODY_B, FONT_COMPACT, FONT_MONO, FONT_SMALL, textWidth } from './measure';
import { fmtSpeed } from './format';
import { reminderToText, type ParsedReminder } from './quickadd';
import { renderReportPng } from './report-png';

export const DEFAULT_SETTINGS: Settings = {
  language: 'id',
  hoverExpand: true,
  dockTop: true,
  splashEnabled: true,
  launchAtLogin: false,
  alertPulse: true,
  alertPopup: true,
  downWarnVal: 5,
  downWarnUnit: 'MB/s',
  upWarnVal: 2,
  upWarnUnit: 'MB/s',
  reminderWindowsNotify: true,
  snoozeMinutes: 10,
  googleClientId: '',
  googleClientSecret: '',
  calendarEnabled: true,
  tasksEnabled: true,
  calendarLeadMinutes: 10,
  mediaEnabled: true,
};

const EMPTY_TICK: SpeedTick = {
  down: 0,
  up: 0,
  sessionRecv: 0,
  sessionSent: 0,
  todayRecv: 0,
  todaySent: 0,
  downHigh: false,
  upHigh: false,
};

const HIST = 40;
const SPLASH_MS = 2600;
const BASE_VIEWS: ViewName[] = ['compact', 'expanded', 'full', 'settings'];
/** Popups wait while the user is typing, deciding or the app is starting / quitting. */
const HOLD_POPUPS: ViewName[] = ['splash', 'quickadd', 'confirm', 'exit'];

export type ToastKind = 'success' | 'info' | 'warning';

export interface ToastData {
  title: string;
  sub: string;
  kind: ToastKind;
}

export interface ConfirmData {
  title: string;
  msg: string;
  primary: string;
  secondary: string;
  danger: boolean;
  onPrimary?: () => void;
  onSecondary?: () => void;
}

export interface SpeedAlertText {
  dir: 'down' | 'up';
  title: string;
  sub: string;
  value: string;
}

const clip = (s: string, n: number) => (s.length > n ? `${s.slice(0, n - 1)}…` : s);

export function errText(e: unknown): string {
  if (typeof e === 'string') return e;
  if (e instanceof Error) return e.message;
  try {
    return JSON.stringify(e);
  } catch {
    return String(e);
  }
}

const basename = (p: string) => p.split(/[\\/]/).pop() ?? p;

function pushHist(hist: number[], v: number): number[] {
  const next = hist.length >= HIST ? hist.slice(hist.length - HIST + 1) : hist.slice();
  next.push(v);
  return next;
}

function cleanSettings(s: Settings): Settings {
  const num = (v: unknown, d: number) => (typeof v === 'number' && Number.isFinite(v) ? v : d);
  return {
    ...s,
    downWarnVal: num(s.downWarnVal, DEFAULT_SETTINGS.downWarnVal),
    upWarnVal: num(s.upWarnVal, DEFAULT_SETTINGS.upWarnVal),
    snoozeMinutes: num(s.snoozeMinutes, DEFAULT_SETTINGS.snoozeMinutes),
    calendarLeadMinutes: num(s.calendarLeadMinutes, DEFAULT_SETTINGS.calendarLeadMinutes),
    googleClientId: (s.googleClientId ?? '').trim(),
    googleClientSecret: (s.googleClientSecret ?? '').trim(),
  };
}

class Store {
  // ------------------------------------------------------ backend mirrors
  settings = $state.raw<Settings>(DEFAULT_SETTINGS);
  info = $state.raw<IslandInfo>({
    anchor: 'top',
    ghost: false,
    docked: true,
    visible: true,
    autostart: false,
    firstRun: false,
  });
  anchor = $state<Anchor>('top');
  ghost = $state(false);
  tick = $state.raw<SpeedTick>(EMPTY_TICK);
  downHist = $state.raw<number[]>(new Array(HIST).fill(0));
  upHist = $state.raw<number[]>(new Array(HIST).fill(0));
  activities = $state.raw<Record<string, Activity>>({});
  reminders = $state.raw<Reminder[]>([]);
  google = $state.raw<GoogleStatus>({
    configured: false,
    connected: false,
    connecting: false,
    email: null,
    lastSync: null,
    error: null,
  });
  gdata = $state.raw<GoogleData>({ events: [], tasks: [] });
  report = $state.raw<UsageReport | null>(null);
  now = $state(Date.now());

  // ------------------------------------------------------ ui state
  view = $state<ViewName>('compact');
  peek = $state(false);
  module = $state<ModuleId>('speed');
  pointerInside = $state(false);
  reportMode = $state<ReportMode>('daily');
  toastData = $state.raw<ToastData>({ title: '', sub: '', kind: 'success' });
  toastSeq = $state(0);
  confirmData = $state.raw<ConfirmData | null>(null);
  alertId = $state<string | null>(null);
  /** Last shown popup (kept after removal so the closing animation has content). */
  alertAct = $state.raw<Activity | null>(null);
  alertSeq = $state(0);
  form = $state<Settings>({ ...DEFAULT_SETTINGS });
  saveState = $state<'idle' | 'saving' | 'saved'>('idle');
  editing = $state.raw<Reminder | null>(null);
  qaText = $state('');
  bounceSeq = $state(0);
  syncing = $state(false);
  ready = $state(false);

  // ------------------------------------------------------ internals
  private booted = false;
  private exiting = false;
  private returnView: ViewName = 'compact';
  private qaReturn: ViewName = 'compact';
  private seen = new Set<string>();
  private queue: string[] = [];
  private transientTok = 0;
  private transientTimer: ReturnType<typeof setTimeout> | undefined;
  private hoverTimer: ReturnType<typeof setTimeout> | undefined;
  private leaveTimer: ReturnType<typeof setTimeout> | undefined;
  private blurTimer: ReturnType<typeof setTimeout> | undefined;
  private hoverSuppressed = false;
  private dialogOpen = false;

  // ------------------------------------------------------ derived
  lang = $derived<Lang>(this.settings.language === 'en' ? 'en' : 'id');
  list = $derived(Object.values(this.activities));
  primary = $derived(pickPrimary(this.list, this.now));
  bubble = $derived(this.settings.mediaEnabled ? pickBubble(this.list, this.now, this.primary) : null);
  media = $derived(this.settings.mediaEnabled ? (this.activities['media'] ?? null) : null);
  modules = $derived.by((): ModuleId[] => {
    const m: ModuleId[] = ['speed', 'reminders'];
    if (this.settings.calendarEnabled || this.settings.tasksEnabled) m.push('calendar');
    if (this.settings.mediaEnabled) m.push('media');
    return m;
  });
  activeModule = $derived<ModuleId>(this.modules.includes(this.module) ? this.module : 'speed');
  dirty = $derived(JSON.stringify(this.form) !== JSON.stringify(this.settings));
  pulsing = $derived(this.settings.alertPulse && (this.tick.downHigh || this.tick.upHigh));
  /** Key for the content cross-fade: a new toast / alert replaces the old one smoothly. */
  contentKey = $derived(
    this.view === 'alert'
      ? `alert:${this.alertSeq}`
      : this.view === 'toast'
        ? `toast:${this.toastSeq}`
        : this.view,
  );
  size = $derived.by((): Size => this.computeSize());

  t = (key: I18nKey, params?: Params) => translate(this.lang, key, params);

  // ====================================================== boot

  async boot(): Promise<void> {
    if (this.booted) return;
    this.booted = true;
    await this.listen();

    const [settings, info, snap, acts, rems, gs, gd] = await Promise.allSettled([
      api.settingsGet(),
      api.islandInfo(),
      api.speedSnapshot(),
      api.activitiesGet(),
      api.remindersList(),
      api.googleStatus(),
      api.googleData(),
    ]);
    if (settings.status === 'fulfilled') {
      this.settings = settings.value;
      this.form = { ...settings.value };
    }
    if (info.status === 'fulfilled') {
      this.info = info.value;
      this.anchor = info.value.anchor;
      this.ghost = info.value.ghost;
    }
    if (snap.status === 'fulfilled') {
      this.tick = snap.value.tick;
      this.downHist = snap.value.downHist.slice(-HIST);
      this.upHist = snap.value.upHist.slice(-HIST);
    }
    if (rems.status === 'fulfilled') this.reminders = rems.value;
    if (gs.status === 'fulfilled') this.google = gs.value;
    if (gd.status === 'fulfilled') this.gdata = gd.value;
    if (acts.status === 'fulfilled') for (const a of acts.value) this.onUpsert(a);

    this.startClock();
    if (this.settings.splashEnabled && !this.info.autostart) {
      this.view = 'splash';
      setTimeout(() => this.finishBoot(), SPLASH_MS + 350);
    } else {
      this.finishBoot();
    }
  }

  private finishBoot() {
    this.ready = true;
    if (this.view === 'splash') this.setView('compact');
    if (this.info.firstRun) {
      setTimeout(() => this.toast(this.t('toast.welcome'), this.t('toast.welcomeSub'), 'info', 4500), 500);
    }
    this.pumpPopups();
  }

  private startClock() {
    const tickNow = () => {
      this.now = Date.now();
      setTimeout(tickNow, 1000 - (Date.now() % 1000) + 5);
    };
    tickNow();
  }

  private async listen() {
    await Promise.all([
      on<SpeedTick>('speed:tick', (p) => this.onTick(p)),
      on<Activity>('activity:upsert', (a) => this.onUpsert(a)),
      on<{ id: string }>('activity:remove', (p) => this.onRemove(p.id)),
      on<Settings>('settings:changed', (s) => this.onSettings(s)),
      on<null>('reminders:changed', () => void this.refreshReminders()),
      on<GoogleStatus>('google:status', (s) => (this.google = s)),
      on<GoogleData>('google:data', (d) => (this.gdata = d)),
      on<{ inside: boolean }>('island:pointer', (p) => this.onPointer(p.inside)),
      on<{ anchor: Anchor }>('island:anchor', (p) => (this.anchor = p.anchor)),
      on<{ on: boolean }>('island:ghost', (p) => this.onGhost(p.on)),
      on<{ on: boolean }>('island:visible', (p) => this.onVisible(p.on)),
      on<{ cmd: string }>('island:command', (p) => this.onCommand(p.cmd)),
      on<{ key: string; count: number }>('island:notice', (p) => this.onNotice(p)),
    ]);
  }

  // ====================================================== backend events

  private onTick(p: SpeedTick) {
    this.tick = p;
    this.downHist = pushHist(this.downHist, p.down);
    this.upHist = pushHist(this.upHist, p.up);
  }

  private onUpsert(a: Activity) {
    this.activities = { ...this.activities, [a.id]: a };
    if (this.alertAct?.id === a.id) this.alertAct = a;
    if (a.popup) this.consider(a);
  }

  private onRemove(id: string) {
    if (!(id in this.activities)) return;
    const next = { ...this.activities };
    delete next[id];
    this.activities = next;
    this.queue = this.queue.filter((q) => q !== id);
    if (this.view === 'alert' && this.alertId === id) this.dismissTransient();
  }

  private onSettings(s: Settings) {
    const clean = !this.dirty;
    this.settings = s;
    if (clean) this.form = { ...s };
  }

  private onPointer(inside: boolean) {
    this.pointerInside = inside;
    clearTimeout(this.hoverTimer);
    clearTimeout(this.leaveTimer);
    if (!inside) this.hoverSuppressed = false;
    if (!this.settings.hoverExpand || this.ghost || !this.ready) return;
    if (inside && this.view === 'compact' && !this.hoverSuppressed) {
      this.hoverTimer = setTimeout(() => {
        if (this.pointerInside && this.view === 'compact') this.openExpanded(undefined, true);
      }, 280);
    } else if (!inside && this.view === 'expanded' && this.peek) {
      this.leaveTimer = setTimeout(() => {
        if (!this.pointerInside && this.view === 'expanded' && this.peek) this.setView('compact');
      }, 450);
    }
  }

  private onGhost(onNow: boolean) {
    const changed = onNow !== this.ghost;
    this.ghost = onNow;
    this.info = { ...this.info, ghost: onNow };
    if (!changed) return;
    if (onNow) {
      // A click-through island can't be folded by hand, so settle it first.
      if (this.view === 'expanded' || this.view === 'full') this.setView('compact');
      this.toast(this.t('toast.ghostOn'), this.t('toast.ghostOnSub'), 'info', 3200);
    } else {
      this.toast(this.t('toast.ghostOff'), this.t('toast.ghostOffSub'), 'info', 2400);
    }
  }

  private onVisible(onNow: boolean) {
    this.info = { ...this.info, visible: onNow };
    if (!onNow && !['settings', 'quickadd', 'confirm', 'exit'].includes(this.view)) {
      this.view = 'compact';
      this.peek = false;
    }
  }

  private onCommand(cmd: string) {
    if (cmd === 'quickadd') this.openQuickAdd();
    else if (cmd === 'settings') this.enterSettings();
    else if (cmd === 'expand') this.openExpanded();
  }

  private onNotice(p: { key: string; count: number }) {
    if (p.key === 'importedV3') {
      this.toast(this.t('toast.imported'), this.t('toast.importedSub', { n: p.count }), 'success', 3600);
      if (this.view === 'full') void this.loadReport();
    }
  }

  // ====================================================== navigation

  setView(v: ViewName, peek = false) {
    if (this.exiting && v !== 'exit') return;
    this.peek = peek && v === 'expanded';
    if (v === this.view) return;
    this.view = v;
  }

  private rememberReturn() {
    if (BASE_VIEWS.includes(this.view)) this.returnView = this.view;
  }

  openExpanded(module?: ModuleId, peek = false) {
    clearTimeout(this.hoverTimer);
    if (module) this.module = module;
    else if (this.view === 'compact') this.module = moduleOf(this.primary);
    this.setView('expanded', peek);
  }

  openFull(module?: ModuleId) {
    if (module) this.module = module;
    this.setView('full');
    if (this.activeModule === 'speed') void this.loadReport();
  }

  collapse(suppressHover = true) {
    if (suppressHover && this.pointerInside) this.hoverSuppressed = true;
    this.setView('compact');
  }

  bounce() {
    this.bounceSeq++;
  }

  /** Click on the island's background (not on a button). */
  tapIsland() {
    switch (this.view) {
      case 'compact':
        clearTimeout(this.hoverTimer);
        this.openExpanded();
        break;
      case 'expanded':
        if (this.peek) {
          this.peek = false;
          this.bounce();
        } else {
          this.collapse();
        }
        break;
      case 'toast':
      case 'alert':
        this.dismissTransient();
        break;
    }
  }

  /** Esc / right click: one step back, like V.3. */
  back() {
    switch (this.view) {
      case 'settings':
        this.settingsBack();
        break;
      case 'full':
        this.setView('expanded');
        break;
      case 'expanded':
        this.collapse();
        break;
      case 'quickadd':
        this.closeQuickAdd();
        break;
      case 'toast':
      case 'alert':
        this.dismissTransient();
        break;
      case 'confirm':
        this.confirmChoose('secondary');
        break;
    }
  }

  /** The window lost focus (click elsewhere): fold away like tapping outside on iPhone. */
  onBlur() {
    clearTimeout(this.blurTimer);
    if (this.dialogOpen) return;
    this.blurTimer = setTimeout(() => {
      if (this.dialogOpen || document.hasFocus()) return;
      if ((this.view === 'expanded' && !this.peek) || this.view === 'full') this.collapse(false);
      else if (this.view === 'settings' && !this.dirty) this.collapse(false);
      else if (this.view === 'quickadd' && !this.qaText.trim()) this.closeQuickAdd();
    }, 140);
  }

  // ====================================================== transients

  toast(title: string, sub = '', kind: ToastKind = 'success', ms = 2600) {
    if (!this.ready || HOLD_POPUPS.includes(this.view) || this.view === 'alert') return;
    this.rememberReturn();
    this.toastData = { title: clip(title, 44), sub: clip(sub, 52), kind };
    this.toastSeq++;
    this.setView('toast');
    this.armTransient(ms);
  }

  private armTransient(ms: number) {
    clearTimeout(this.transientTimer);
    const tok = ++this.transientTok;
    this.transientTimer = setTimeout(() => this.dismissTransient(tok), ms);
  }

  dismissTransient(tok?: number) {
    if (tok !== undefined && tok !== this.transientTok) return;
    if (this.view !== 'toast' && this.view !== 'alert') return;
    this.transientTok++;
    clearTimeout(this.transientTimer);
    this.setView(this.returnView);
    this.pumpPopups();
  }

  fail(e: unknown) {
    console.error(e);
    this.toast(this.t('toast.error'), errText(e), 'warning', 3600);
  }

  confirm(cfg: ConfirmData) {
    if (this.view === 'confirm' || this.exiting) return;
    this.rememberReturn();
    this.confirmData = cfg;
    this.setView('confirm');
  }

  confirmChoose(which: 'primary' | 'secondary') {
    const cfg = this.confirmData;
    if (this.view !== 'confirm' || !cfg) return;
    this.setView(this.returnView);
    const cb = which === 'primary' ? cfg.onPrimary : cfg.onSecondary;
    cb?.();
    this.pumpPopups();
  }

  // ====================================================== popups (activity alerts)

  private consider(a: Activity) {
    const key = popupKeyOf(a);
    if (this.seen.has(key)) return;
    this.seen.add(key);
    if (this.seen.size > 400) this.seen = new Set([...this.seen].slice(-200));
    if (!this.info.visible) return; // Windows notifications cover a hidden island
    if (!this.queue.includes(a.id)) this.queue.push(a.id);
    this.pumpPopups();
  }

  pumpPopups() {
    if (!this.ready || HOLD_POPUPS.includes(this.view)) return;
    const now = Date.now();
    this.queue = this.queue.filter((id) => {
      const a = this.activities[id];
      return !!a && alive(a, now);
    });
    if (!this.queue.length) return;
    this.queue.sort((x, y) => byPriority(this.activities[x], this.activities[y]));
    const next = this.activities[this.queue[0]];
    if (this.view === 'alert' && this.alertAct && next.priority <= this.alertAct.priority) return;
    this.queue.shift();
    this.rememberReturn();
    this.alertId = next.id;
    this.alertAct = next;
    this.alertSeq++;
    this.setView('alert');
    this.armTransient(alertDurationMs(next));
  }

  /** Runs an activity button (snooze / done / open / dismiss / settings…). */
  async act(a: Activity, action: string) {
    if (action === 'settings') {
      api.activityAction(a.id, 'dismiss').catch(() => {});
      this.enterSettings();
      return;
    }
    if (this.view === 'alert' && this.alertId === a.id) this.dismissTransient();
    try {
      await api.activityAction(a.id, action);
      if (a.source === 'reminder' && action === 'snooze') {
        this.toast(this.t('rem.snoozed', { n: this.settings.snoozeMinutes }), a.title, 'info');
      } else if (a.source === 'reminder' && action === 'done') {
        this.toast(this.t('rem.completed'), a.title, 'success');
      }
    } catch (e) {
      this.fail(e);
    }
  }

  speedAlertText(a: Activity): SpeedAlertText {
    const dir: 'down' | 'up' = a.data?.dir === 'up' ? 'up' : 'down';
    const thr = `${Number(a.data?.thresholdVal ?? 0)} ${a.data?.thresholdUnit ?? ''}`.trim();
    return {
      dir,
      title: this.t(dir === 'down' ? 'alert.downTitle' : 'alert.upTitle'),
      sub: this.t('alert.above', { v: thr }),
      value: fmtSpeed(Number(a.data?.value ?? 0)),
    };
  }

  /** Right-hand label of a compact activity: countdown or "now". */
  compactLabel(a: Activity): string {
    const at = a.startsAt ?? this.now;
    if (a.source === 'calendar') {
      return this.now >= at ? this.t('cal.now') : (fmtCountdown(this.lang, at, this.now) ?? this.t('cal.now'));
    }
    if (a.kind === 'due') return this.t('rem.now');
    return fmtCountdown(this.lang, at, this.now) ?? this.t('rem.now');
  }

  // ====================================================== sizes

  private computeSize(): Size {
    const v = this.view;
    const base = VIEW_SIZES[v];
    if (v === 'compact') {
      const p = this.primary;
      if (!p) return base;
      const w = 16 + 22 + 9 + textWidth(p.title, FONT_COMPACT) + 14 + textWidth(this.compactLabel(p), FONT_MONO) + 18;
      return { ...base, w: fitWidth(w, COMPACT_MIN, COMPACT_MAX) };
    }
    if (v === 'toast') {
      const d = this.toastData;
      const tw = Math.max(textWidth(d.title, FONT_BODY_B), textWidth(d.sub, FONT_SMALL));
      return { ...base, w: fitWidth(58 + tw + 30, 230, 420) };
    }
    if (v === 'alert' && this.alertAct?.source === 'speed') {
      const s = this.speedAlertText(this.alertAct);
      const tw = Math.max(textWidth(s.title, FONT_BODY_B), textWidth(s.sub, FONT_SMALL));
      const vw = textWidth(`↓ ${s.value}`, FONT_MONO);
      return { w: fitWidth(58 + tw + 24 + vw + 22, 260, 430), h: 64, r: 32 };
    }
    return base;
  }

  // ====================================================== settings

  enterSettings() {
    if (this.exiting) return;
    if (this.view !== 'settings') {
      this.form = { ...this.settings };
      this.saveState = 'idle';
    }
    this.setView('settings');
  }

  settingsBack() {
    if (!this.dirty) {
      this.setView('expanded');
      return;
    }
    this.confirm({
      title: this.t('confirm.leaveTitle'),
      msg: this.t('confirm.leaveMsg'),
      primary: this.t('confirm.leave'),
      secondary: this.t('confirm.cancel'),
      danger: true,
      onPrimary: () => {
        this.form = { ...this.settings };
        this.setView('expanded');
      },
    });
  }

  discardSettings() {
    this.form = { ...this.settings };
  }

  async saveSettings() {
    if (this.saveState === 'saving') return;
    this.saveState = 'saving';
    const started = Date.now();
    try {
      const saved = await api.settingsSave(cleanSettings($state.snapshot(this.form) as Settings));
      await new Promise((r) => setTimeout(r, Math.max(0, 380 - (Date.now() - started))));
      this.settings = saved;
      this.form = { ...saved };
      this.saveState = 'saved';
      setTimeout(() => {
        if (this.saveState === 'saved') this.saveState = 'idle';
      }, 1500);
    } catch (e) {
      this.saveState = 'idle';
      this.fail(e);
    }
  }

  // ====================================================== speed

  askResetSession() {
    this.confirm({
      title: this.t('confirm.resetTitle'),
      msg: this.t('confirm.resetMsg'),
      primary: this.t('confirm.reset'),
      secondary: this.t('confirm.cancel'),
      danger: true,
      onPrimary: () => void this.resetSession(),
    });
  }

  private async resetSession() {
    try {
      await api.speedResetSession();
      this.tick = { ...this.tick, sessionRecv: 0, sessionSent: 0 };
      this.toast(this.t('toast.sessionReset'), this.t('toast.sessionResetSub'), 'success');
    } catch (e) {
      this.fail(e);
    }
  }

  async loadReport(mode: ReportMode = this.reportMode) {
    try {
      const r = await api.usageReport(mode);
      if (mode === this.reportMode) this.report = r;
    } catch (e) {
      console.warn('usage_report', e);
    }
  }

  setReportMode(mode: ReportMode) {
    if (mode === this.reportMode) return;
    this.reportMode = mode;
    void this.loadReport(mode);
  }

  async exportReport() {
    const rep = this.report;
    if (!rep) return;
    this.dialogOpen = true;
    try {
      const url = renderReportPng(rep, this.lang);
      const path = await api.exportReportPng(url, `Island-${rep.mode}-${rep.today}.png`);
      if (path) this.toast(this.t('toast.exported'), basename(path), 'success', 3000);
    } catch (e) {
      this.toast(this.t('toast.exportFailed'), errText(e), 'warning', 3600);
    } finally {
      this.dialogOpen = false;
    }
  }

  async importV3() {
    this.dialogOpen = true;
    try {
      const n = await api.importV3History();
      if (n == null) return;
      this.toast(this.t('toast.imported'), this.t('toast.importedSub', { n }), 'success', 3200);
      void this.loadReport();
    } catch (e) {
      this.fail(e);
    } finally {
      this.dialogOpen = false;
    }
  }

  // ====================================================== island controls

  toggleGhost() {
    api.islandSetGhost(!this.ghost).catch((e) => this.fail(e));
  }

  quit() {
    if (this.exiting) return;
    this.view = 'exit';
    this.exiting = true;
    setTimeout(() => void api.appQuit(), 480);
  }

  openUrl(url: string) {
    api.openUrl(url).catch((e) => this.fail(e));
  }

  // ====================================================== reminders

  async refreshReminders() {
    try {
      this.reminders = await api.remindersList();
    } catch (e) {
      console.warn('reminders_list', e);
    }
  }

  openQuickAdd(edit: Reminder | null = null) {
    if (this.exiting || this.view === 'confirm') return;
    if (this.view !== 'quickadd') {
      this.qaReturn = BASE_VIEWS.includes(this.view) ? this.view : this.returnView;
    }
    this.editing = edit;
    this.qaText = edit ? reminderToText(edit, this.lang, Date.now()) : '';
    this.setView('quickadd');
    api.islandFocus().catch(() => {});
  }

  closeQuickAdd() {
    if (this.view !== 'quickadd') return;
    this.setView(this.qaReturn);
    this.pumpPopups();
  }

  async submitQuickAdd(p: ParsedReminder): Promise<boolean> {
    const title = p.title.trim() || this.t('qa.untitled');
    try {
      if (this.editing) await api.reminderUpdate(this.editing.id, title, p.dueAt, p.repeat);
      else await api.reminderAdd(title, p.dueAt, p.repeat);
    } catch (e) {
      this.fail(e);
      return false;
    }
    this.qaText = '';
    this.closeQuickAdd();
    this.toast(this.t('rem.saved'), `${title} · ${fmtDue(this.lang, p.dueAt, Date.now())}`, 'success', 2800);
    return true;
  }

  completeReminder(r: Reminder) {
    api.reminderComplete(r.id).catch((e) => this.fail(e));
  }

  snoozeReminder(r: Reminder) {
    api.reminderSnooze(r.id, null).catch((e) => this.fail(e));
  }

  askDeleteReminder(r: Reminder) {
    this.confirm({
      title: this.t('confirm.deleteTitle'),
      msg: this.t('confirm.deleteMsg', { title: clip(r.title, 32) }),
      primary: this.t('confirm.delete'),
      secondary: this.t('confirm.cancel'),
      danger: true,
      onPrimary: () => {
        api
          .reminderDelete(r.id)
          .then(() => this.toast(this.t('rem.deleted'), r.title, 'info'))
          .catch((e) => this.fail(e));
      },
    });
  }

  // ====================================================== google

  async connectGoogle() {
    try {
      const s = await api.googleConnect();
      this.google = s;
      if (s.connected) this.toast(this.t('toast.googleConnected'), s.email ?? '', 'success', 3000);
    } catch (e) {
      this.toast(this.t('toast.error'), googleErrorText(this.lang, errText(e)), 'warning', 4200);
    }
  }

  askDisconnectGoogle() {
    this.confirm({
      title: this.t('confirm.disconnectTitle'),
      msg: this.t('confirm.disconnectMsg'),
      primary: this.t('confirm.disconnect'),
      secondary: this.t('confirm.cancel'),
      danger: true,
      onPrimary: () => void this.disconnectGoogle(),
    });
  }

  private async disconnectGoogle() {
    try {
      this.google = await api.googleDisconnect();
      this.gdata = { events: [], tasks: [] };
      this.toast(this.t('toast.googleDisconnected'), '', 'info');
    } catch (e) {
      this.fail(e);
    }
  }

  syncGoogle() {
    if (this.syncing) return;
    this.syncing = true;
    api.googleSyncNow().catch((e) => this.fail(e));
    setTimeout(() => (this.syncing = false), 1400);
  }

  // ====================================================== media

  mediaControl(action: 'toggle' | 'next' | 'prev') {
    api.mediaControl(action).catch((e) => this.fail(e));
  }
}

export const store = new Store();

/** Translate with the current language (reactive inside templates). */
export const t = (key: I18nKey, params?: Params) => translate(store.lang, key, params);

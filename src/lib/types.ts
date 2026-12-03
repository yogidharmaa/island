// Shapes shared with the Rust backend (serde camelCase).

export type Lang = 'id' | 'en';
export type SpeedUnit = 'KB/s' | 'MB/s' | 'Kbps' | 'Mbps';
export type Repeat = 'none' | 'daily' | 'weekly' | 'weekdays';
export type Anchor = 'top' | 'bottom';
export type ReportMode = 'daily' | 'weekly' | 'monthly';
export type ModuleId = 'speed' | 'reminders' | 'calendar' | 'media';
export type ViewName =
  | 'splash'
  | 'compact'
  | 'expanded'
  | 'full'
  | 'settings'
  | 'quickadd'
  | 'toast'
  | 'confirm'
  | 'alert'
  | 'exit';

export interface Settings {
  language: Lang;
  hoverExpand: boolean;
  dockTop: boolean;
  splashEnabled: boolean;
  launchAtLogin: boolean;
  alertPulse: boolean;
  alertPopup: boolean;
  downWarnVal: number;
  downWarnUnit: SpeedUnit;
  upWarnVal: number;
  upWarnUnit: SpeedUnit;
  reminderWindowsNotify: boolean;
  snoozeMinutes: number;
  googleClientId: string;
  googleClientSecret: string;
  calendarEnabled: boolean;
  tasksEnabled: boolean;
  calendarLeadMinutes: number;
  mediaEnabled: boolean;
}

export interface SpeedTick {
  down: number;
  up: number;
  sessionRecv: number;
  sessionSent: number;
  todayRecv: number;
  todaySent: number;
  downHigh: boolean;
  upHigh: boolean;
}

export interface SpeedSnapshot {
  tick: SpeedTick;
  downHist: number[];
  upHist: number[];
}

export interface Bucket {
  /** `00`..`21` (daily), `YYYY-MM-DD` (weekly) or `YYYY-MM` (monthly) */
  key: string;
  recv: number;
  sent: number;
  current: boolean;
  apps: string[];
}

export interface UsageReport {
  mode: ReportMode;
  today: string;
  buckets: Bucket[];
  recv: number;
  sent: number;
  sum7: number;
  month: number;
}

export type ActivitySlot = 'primary' | 'bubble' | 'none';

export interface Activity {
  id: string;
  source: 'speed' | 'reminder' | 'calendar' | 'tasks' | 'media' | 'system';
  kind: string;
  title: string;
  subtitle: string | null;
  startsAt: number | null;
  endsAt: number | null;
  priority: number;
  slot: ActivitySlot;
  popup: boolean;
  popupKey: string;
  expiresAt: number | null;
  artwork: string | null;
  actions: string[];
  // eslint-disable-next-line @typescript-eslint/no-explicit-any
  data: any;
  updatedAt: number;
}

export interface Reminder {
  id: number;
  title: string;
  dueAt: number;
  repeat: Repeat;
  done: boolean;
  firedAt: number | null;
  snoozedUntil: number | null;
  createdAt: number;
}

export interface GoogleStatus {
  configured: boolean;
  connected: boolean;
  connecting: boolean;
  email: string | null;
  lastSync: number | null;
  error: string | null;
}

export interface CalEvent {
  id: string;
  title: string;
  start: number;
  end: number;
  allDay: boolean;
  location: string | null;
  link: string | null;
}

export interface TaskItem {
  id: string;
  title: string;
  due: string | null;
  list: string;
  overdue: boolean;
}

export interface GoogleData {
  events: CalEvent[];
  tasks: TaskItem[];
}

export interface IslandInfo {
  anchor: Anchor;
  ghost: boolean;
  docked: boolean;
  visible: boolean;
  autostart: boolean;
  firstRun: boolean;
}

export interface HitRect {
  x: number;
  y: number;
  w: number;
  h: number;
}

export interface MediaData {
  artist: string;
  album: string;
  app: string;
  playing: boolean;
  positionMs: number;
  durationMs: number;
  positionAt: number;
}

export interface Size {
  w: number;
  h: number;
  r: number;
}

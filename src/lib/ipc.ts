// Typed wrappers around Tauri commands and events (names match src-tauri/src/commands.rs).
import { invoke } from '@tauri-apps/api/core';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import type {
  Activity,
  GoogleData,
  GoogleStatus,
  HitRect,
  IslandInfo,
  Reminder,
  ReportMode,
  Repeat,
  Settings,
  SpeedSnapshot,
  UsageReport,
} from './types';

export const api = {
  islandSetHitRects: (rects: HitRect[]) => invoke<void>('island_set_hit_rects', { rects }),
  islandStartDrag: () => invoke<void>('island_start_drag'),
  islandInfo: () => invoke<IslandInfo>('island_info'),
  islandSetGhost: (on: boolean) => invoke<void>('island_set_ghost', { on }),
  islandFocus: () => invoke<void>('island_focus'),
  islandHide: () => invoke<void>('island_hide'),
  appQuit: () => invoke<void>('app_quit'),
  openUrl: (url: string) => invoke<void>('open_url', { url }),

  settingsGet: () => invoke<Settings>('settings_get'),
  settingsSave: (settings: Settings) => invoke<Settings>('settings_save', { settings }),

  speedSnapshot: () => invoke<SpeedSnapshot>('speed_snapshot'),
  speedResetSession: () => invoke<void>('speed_reset_session'),
  usageReport: (mode: ReportMode) => invoke<UsageReport>('usage_report', { mode }),
  exportReportPng: (dataUrl: string, fileName: string) =>
    invoke<string | null>('export_report_png', { dataUrl, fileName }),
  importV3History: () => invoke<number | null>('import_v3_history'),

  activitiesGet: () => invoke<Activity[]>('activities_get'),
  activityAction: (id: string, action: string) => invoke<void>('activity_action', { id, action }),

  remindersList: () => invoke<Reminder[]>('reminders_list'),
  reminderAdd: (title: string, dueAt: number, repeat: Repeat) =>
    invoke<Reminder>('reminder_add', { title, dueAt, repeat }),
  reminderUpdate: (id: number, title: string, dueAt: number, repeat: Repeat) =>
    invoke<void>('reminder_update', { id, title, dueAt, repeat }),
  reminderDelete: (id: number) => invoke<void>('reminder_delete', { id }),
  reminderComplete: (id: number) => invoke<void>('reminder_complete', { id }),
  reminderSnooze: (id: number, minutes: number | null = null) => invoke<void>('reminder_snooze', { id, minutes }),

  googleStatus: () => invoke<GoogleStatus>('google_status'),
  googleData: () => invoke<GoogleData>('google_data'),
  googleConnect: () => invoke<GoogleStatus>('google_connect'),
  googleDisconnect: () => invoke<GoogleStatus>('google_disconnect'),
  googleSyncNow: () => invoke<void>('google_sync_now'),

  mediaControl: (action: 'toggle' | 'next' | 'prev') => invoke<void>('media_control', { action }),
};

/** Subscribes to a backend event and unwraps its payload. */
export function on<T>(event: string, cb: (payload: T) => void): Promise<UnlistenFn> {
  return listen<T>(event, (e) => cb(e.payload));
}

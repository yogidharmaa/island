//! Tauri commands called from the Svelte UI via `invoke()`.
//! JS uses camelCase argument names (e.g. `dueAt`); Tauri maps them to snake_case.

use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use tauri::{AppHandle, Emitter, Manager, State};
use tauri_plugin_autostart::ManagerExt;
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_opener::OpenerExt;

use crate::activity::Activity;
use crate::google::{self, GoogleData, GoogleStatus};
use crate::island::{self, HitRect, IslandInfo};
use crate::reminders::{self, Reminder};
use crate::settings::Settings;
use crate::speed::{self, SpeedSnapshot, UsageReport};
use crate::state::AppState;
use crate::{db, media, util};

// ------------------------------------------------------------------ island

#[tauri::command]
pub fn island_set_hit_rects(app: AppHandle, rects: Vec<HitRect>) {
    island::set_hit_rects(&app, rects);
}

#[tauri::command]
pub fn island_start_drag(app: AppHandle) -> Result<(), String> {
    island::start_drag(&app)
}

#[tauri::command]
pub fn island_info(app: AppHandle) -> IslandInfo {
    island::info(&app)
}

#[tauri::command]
pub fn island_set_ghost(app: AppHandle, on: bool) {
    island::set_ghost(&app, on);
}

#[tauri::command]
pub fn island_focus(app: AppHandle) {
    island::focus(&app);
}

#[tauri::command]
pub fn island_hide(app: AppHandle) {
    island::hide(&app);
}

#[tauri::command]
pub fn app_quit(app: AppHandle) {
    crate::quit(&app);
}

#[tauri::command]
pub fn open_url(app: AppHandle, url: String) -> Result<(), String> {
    if !(url.starts_with("https://") || url.starts_with("http://")) {
        return Err("bad_url".into());
    }
    app.opener().open_url(url, None::<&str>).map_err(util::err)
}

// ------------------------------------------------------------------ settings

#[tauri::command]
pub fn settings_get(state: State<'_, AppState>) -> Settings {
    state.settings()
}

#[tauri::command]
pub fn settings_save(
    app: AppHandle,
    state: State<'_, AppState>,
    settings: Settings,
) -> Result<Settings, String> {
    let new = settings.sanitize();
    let old = state.settings();
    {
        let json = serde_json::to_string(&new).map_err(util::err)?;
        let conn = state.db.lock().map_err(util::err)?;
        db::kv_set(&conn, "settings", &json).map_err(util::err)?;
    }
    if let Ok(mut s) = state.settings.write() {
        *s = new.clone();
    }

    if new.launch_at_login != old.launch_at_login {
        let manager = app.autolaunch();
        let result = if new.launch_at_login {
            manager.enable()
        } else {
            manager.disable()
        };
        if let Err(e) = result {
            eprintln!("[autostart] {e}");
        }
    }
    if new.dock_top != old.dock_top {
        if !new.dock_top {
            island::remember_current_position(&app);
        }
        island::reposition(&app);
    }
    let google_changed = new.google_client_id != old.google_client_id
        || new.google_client_secret != old.google_client_secret
        || new.calendar_enabled != old.calendar_enabled
        || new.tasks_enabled != old.tasks_enabled;
    if google_changed {
        state.google_wake.notify_one();
    }
    if !new.calendar_enabled {
        state.bus.remove_prefix("cal:");
    }
    if !new.media_enabled {
        state.bus.remove("media");
    }
    let _ = app.emit("settings:changed", &new);
    google::emit_status(&app);
    Ok(new)
}

// ------------------------------------------------------------------ speed

#[tauri::command]
pub fn speed_snapshot(app: AppHandle) -> Result<SpeedSnapshot, String> {
    speed::snapshot(&app).ok_or_else(|| "unavailable".to_string())
}

#[tauri::command]
pub fn speed_reset_session(app: AppHandle) {
    speed::reset_session(&app);
}

#[tauri::command]
pub async fn usage_report(app: AppHandle, mode: String) -> Result<UsageReport, String> {
    speed::report(&app, &mode)
}

/// Saves the PNG rendered by the UI (data URL) through a native "Save as" dialog.
#[tauri::command]
pub async fn export_report_png(
    app: AppHandle,
    data_url: String,
    file_name: String,
) -> Result<Option<String>, String> {
    let b64 = data_url
        .split_once(',')
        .map(|(_, b)| b.to_string())
        .ok_or_else(|| "bad_data".to_string())?;
    let bytes = STANDARD.decode(b64.as_bytes()).map_err(util::err)?;
    let picked = app
        .dialog()
        .file()
        .add_filter("PNG Image", &["png"])
        .set_file_name(file_name)
        .blocking_save_file();
    let Some(file) = picked else { return Ok(None) };
    let mut path = file.into_path().map_err(util::err)?;
    if path.extension().is_none() {
        path.set_extension("png");
    }
    std::fs::write(&path, &bytes).map_err(util::err)?;
    Ok(Some(path.display().to_string()))
}

/// Lets the user pick a `netspeed_stats.json` from NetSpeed Monitor V.2/V.3.
#[tauri::command]
pub async fn import_v3_history(app: AppHandle) -> Result<Option<u32>, String> {
    let picked = app
        .dialog()
        .file()
        .add_filter("NetSpeed Monitor JSON", &["json"])
        .blocking_pick_file();
    let Some(file) = picked else { return Ok(None) };
    let path = file.into_path().map_err(util::err)?;
    speed::import_v3(&app, &path).map(Some)
}

// ------------------------------------------------------------------ activities

#[tauri::command]
pub fn activities_get(state: State<'_, AppState>) -> Vec<Activity> {
    state.bus.snapshot()
}

#[tauri::command]
pub async fn activity_action(app: AppHandle, id: String, action: String) -> Result<(), String> {
    if let Some(rest) = id.strip_prefix("reminder:") {
        let rid: i64 = rest.parse().map_err(util::err)?;
        return match action.as_str() {
            "done" => reminders::complete(&app, rid),
            "snooze" => reminders::snooze(&app, rid, None),
            _ => Ok(()),
        };
    }
    if id.starts_with("cal:") {
        return match action.as_str() {
            "open" => google::open_event(&app, &id),
            _ => {
                google::dismiss(&app, &id);
                Ok(())
            }
        };
    }
    if id == "media" {
        let act = action.clone();
        return tauri::async_runtime::spawn_blocking(move || media::control(&act))
            .await
            .map_err(util::err)?;
    }
    // Speed alerts, Google re-auth notice, …: dismissing just removes them.
    app.state::<AppState>().bus.remove(&id);
    Ok(())
}

// ------------------------------------------------------------------ reminders

#[tauri::command]
pub fn reminders_list(app: AppHandle) -> Result<Vec<Reminder>, String> {
    reminders::list(&app)
}

#[tauri::command]
pub fn reminder_add(
    app: AppHandle,
    title: String,
    due_at: i64,
    repeat: String,
) -> Result<Reminder, String> {
    reminders::add(&app, &title, due_at, &repeat)
}

#[tauri::command]
pub fn reminder_update(
    app: AppHandle,
    id: i64,
    title: String,
    due_at: i64,
    repeat: String,
) -> Result<(), String> {
    reminders::update(&app, id, &title, due_at, &repeat)
}

#[tauri::command]
pub fn reminder_delete(app: AppHandle, id: i64) -> Result<(), String> {
    reminders::delete(&app, id)
}

#[tauri::command]
pub fn reminder_complete(app: AppHandle, id: i64) -> Result<(), String> {
    reminders::complete(&app, id)
}

#[tauri::command]
pub fn reminder_snooze(app: AppHandle, id: i64, minutes: Option<u32>) -> Result<(), String> {
    reminders::snooze(&app, id, minutes)
}

// ------------------------------------------------------------------ google

#[tauri::command]
pub fn google_status(app: AppHandle) -> GoogleStatus {
    google::status(&app)
}

#[tauri::command]
pub fn google_data(app: AppHandle) -> GoogleData {
    google::data(&app)
}

#[tauri::command]
pub async fn google_connect(app: AppHandle) -> Result<GoogleStatus, String> {
    google::connect(app).await
}

#[tauri::command]
pub async fn google_disconnect(app: AppHandle) -> Result<GoogleStatus, String> {
    google::disconnect(app).await
}

#[tauri::command]
pub fn google_sync_now(app: AppHandle) {
    google::sync_now(&app);
}

// ------------------------------------------------------------------ media

#[tauri::command]
pub async fn media_control(action: String) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || media::control(&action))
        .await
        .map_err(util::err)?
}

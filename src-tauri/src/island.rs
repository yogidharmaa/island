//! The island window: docking / positioning per monitor, click-through
//! hit-testing (only the pill itself catches the mouse), ghost mode,
//! drag-to-move with magnetic snap, visibility and global shortcuts.

use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager, PhysicalPosition, WebviewWindow, WindowEvent};

use crate::state::AppState;
use crate::util;
use crate::win;

pub const LABEL: &str = "island";

/// Area (logical px, relative to the window) that should receive the mouse.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
pub struct HitRect {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

impl HitRect {
    fn contains(&self, x: f64, y: f64) -> bool {
        x >= self.x && x <= self.x + self.w && y >= self.y && y <= self.y + self.h
    }
}

pub struct IslandState {
    pub rects: Vec<HitRect>,
    pub ghost: bool,
    pub visible: bool,
    /// `top` (island grows down) or `bottom` (island grows up).
    pub anchor: String,
    pub pos: (i32, i32),
    pub size: (u32, u32),
    pub scale: f64,
    pub suppress_moves_until: Option<Instant>,
    pub last_move: Option<Instant>,
}

impl Default for IslandState {
    fn default() -> Self {
        Self {
            rects: Vec::new(),
            ghost: false,
            visible: false,
            anchor: "top".into(),
            pos: (0, 0),
            size: (520, 480),
            scale: 1.0,
            suppress_moves_until: None,
            last_move: None,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct IslandInfo {
    pub anchor: String,
    pub ghost: bool,
    pub docked: bool,
    pub visible: bool,
    pub autostart: bool,
    pub first_run: bool,
}

#[derive(Debug, Clone, Serialize)]
struct PointerPayload {
    inside: bool,
}

#[derive(Debug, Clone, Serialize)]
struct AnchorPayload {
    anchor: String,
}

#[derive(Debug, Clone, Serialize)]
struct FlagPayload {
    on: bool,
}

#[derive(Debug, Clone, Serialize)]
struct CommandPayload {
    cmd: String,
}

static FINALIZER_RUNNING: AtomicBool = AtomicBool::new(false);

pub fn window(app: &AppHandle) -> Option<WebviewWindow> {
    app.get_webview_window(LABEL)
}

pub fn info(app: &AppHandle) -> IslandInfo {
    let st = app.state::<AppState>();
    let docked = st.settings().dock_top;
    let (anchor, ghost, visible) = st
        .island
        .lock()
        .map(|i| (i.anchor.clone(), i.ghost, i.visible))
        .unwrap_or(("top".into(), false, true));
    IslandInfo {
        anchor,
        ghost,
        docked,
        visible,
        autostart: st.autostart,
        first_run: st.first_run,
    }
}

/// Positions and shows the window, and wires window events.
pub fn setup(app: &AppHandle) -> Result<(), String> {
    let win = window(app).ok_or_else(|| "island window missing".to_string())?;
    let scale = win.scale_factor().unwrap_or(1.0);
    let size = win
        .outer_size()
        .map(|s| (s.width, s.height))
        .unwrap_or((520, 480));
    let pos = win.outer_position().map(|p| (p.x, p.y)).unwrap_or((0, 0));
    {
        let st = app.state::<AppState>();
        if let Ok(mut i) = st.island.lock() {
            i.scale = scale;
            i.size = size;
            i.pos = pos;
        };
    }
    reposition(app);

    let handle = app.clone();
    win.on_window_event(move |event| match event {
        WindowEvent::Moved(p) => on_moved(&handle, p.x, p.y),
        WindowEvent::Resized(s) => {
            let st = handle.state::<AppState>();
            if let Ok(mut i) = st.island.lock() {
                i.size = (s.width, s.height);
            };
        }
        WindowEvent::ScaleFactorChanged { scale_factor, .. } => {
            let st = handle.state::<AppState>();
            if let Ok(mut i) = st.island.lock() {
                i.scale = *scale_factor;
            };
        }
        _ => {}
    });

    let _ = win.set_ignore_cursor_events(true);
    win.show().map_err(util::err)?;
    {
        let st = app.state::<AppState>();
        if let Ok(mut i) = st.island.lock() {
            i.visible = true;
        };
    }
    Ok(())
}

// ------------------------------------------------------------ positioning

struct Area {
    x: i32,
    y: i32,
    w: i32,
    h: i32,
}

fn clamp_i(v: i32, lo: i32, hi: i32) -> i32 {
    if hi < lo {
        lo
    } else {
        v.clamp(lo, hi)
    }
}

/// Work area (taskbar excluded) of the monitor containing / nearest to `(x, y)`.
fn work_area_at(win: &WebviewWindow, x: i32, y: i32) -> Option<Area> {
    let monitors = win.available_monitors().ok()?;
    let mut best: Option<(i64, Area)> = None;
    for m in monitors {
        let wa = m.work_area();
        let area = Area {
            x: wa.position.x,
            y: wa.position.y,
            w: wa.size.width as i32,
            h: wa.size.height as i32,
        };
        let dx = if x < area.x {
            area.x - x
        } else if x > area.x + area.w {
            x - (area.x + area.w)
        } else {
            0
        };
        let dy = if y < area.y {
            area.y - y
        } else if y > area.y + area.h {
            y - (area.y + area.h)
        } else {
            0
        };
        let dist = i64::from(dx) * i64::from(dx) + i64::from(dy) * i64::from(dy);
        if best.as_ref().map_or(true, |(d, _)| dist < *d) {
            best = Some((dist, area));
        }
    }
    best.map(|(_, a)| a)
}

fn dock_pos(area: &Area, size: (u32, u32)) -> (i32, i32) {
    (area.x + (area.w - size.0 as i32) / 2, area.y)
}

/// Moves the window to its dock (top-center) or its saved home, clamped to the
/// monitor work area, and tells the UI which way the island grows.
pub fn reposition(app: &AppHandle) {
    let Some(win) = window(app) else { return };
    let st = app.state::<AppState>();
    let dock = st.settings().dock_top;
    let (size, cur) = st
        .island
        .lock()
        .map(|i| (i.size, i.pos))
        .unwrap_or(((520, 480), (0, 0)));
    let home = st
        .persisted
        .lock()
        .ok()
        .and_then(|p| match (p.home_x, p.home_y) {
            (Some(x), Some(y)) => Some((x, y)),
            _ => None,
        });

    let (w, h) = (size.0 as i32, size.1 as i32);
    let reference = if dock { cur } else { home.unwrap_or(cur) };
    let Some(area) = work_area_at(&win, reference.0 + w / 2, reference.1 + 20) else {
        return;
    };

    let (x, y) = if dock || home.is_none() {
        dock_pos(&area, size)
    } else {
        let (hx, hy) = home.unwrap_or(cur);
        (
            clamp_i(hx, area.x, area.x + area.w - w),
            clamp_i(hy, area.y, area.y + area.h - h),
        )
    };
    let anchor = if !dock && y + h / 2 > area.y + area.h / 2 {
        "bottom"
    } else {
        "top"
    };

    if let Ok(mut i) = st.island.lock() {
        i.suppress_moves_until = Some(Instant::now() + Duration::from_millis(500));
        i.pos = (x, y);
        i.anchor = anchor.to_string();
    }
    let _ = win.set_position(PhysicalPosition::new(x, y));
    let _ = app.emit(
        "island:anchor",
        AnchorPayload {
            anchor: anchor.to_string(),
        },
    );
}

fn on_moved(app: &AppHandle, x: i32, y: i32) {
    let st = app.state::<AppState>();
    let suppressed = match st.island.lock() {
        Ok(mut i) => {
            i.pos = (x, y);
            let s = i.suppress_moves_until.map_or(false, |t| Instant::now() < t);
            if !s {
                i.last_move = Some(Instant::now());
            }
            s
        }
        Err(_) => true,
    };
    if suppressed || FINALIZER_RUNNING.swap(true, Ordering::SeqCst) {
        return;
    }
    let handle = app.clone();
    let spawned = std::thread::Builder::new()
        .name("island-drag-end".into())
        .spawn(move || {
            loop {
                std::thread::sleep(Duration::from_millis(120));
                let idle = {
                    let st = handle.state::<AppState>();
                    let last = st.island.lock().ok().and_then(|i| i.last_move);
                    last.map_or(true, |t| t.elapsed() >= Duration::from_millis(350))
                };
                if idle {
                    break;
                }
            }
            FINALIZER_RUNNING.store(false, Ordering::SeqCst);
            finish_drag(&handle);
        });
    if spawned.is_err() {
        FINALIZER_RUNNING.store(false, Ordering::SeqCst);
    }
}

/// Called once a user drag has settled: magnetic snap to top-center, clamp, persist.
fn finish_drag(app: &AppHandle) {
    let st = app.state::<AppState>();
    if st.settings().dock_top {
        reposition(app);
        return;
    }
    let Some(win) = window(app) else { return };
    let (pos, size, scale) = st
        .island
        .lock()
        .map(|i| (i.pos, i.size, i.scale))
        .unwrap_or(((0, 0), (520, 480), 1.0));
    let mut home = pos;
    if let Some(area) = work_area_at(&win, pos.0 + size.0 as i32 / 2, pos.1 + 20) {
        let (dx, dy) = dock_pos(&area, size);
        let snap_x = (60.0 * scale) as i32;
        let snap_y = (48.0 * scale) as i32;
        if (pos.0 - dx).abs() < snap_x && (pos.1 - dy).abs() < snap_y {
            home = (dx, dy);
        }
    }
    if let Ok(mut p) = st.persisted.lock() {
        p.home_x = Some(home.0);
        p.home_y = Some(home.1);
    }
    st.save_persisted();
    reposition(app);
}

/// Saves the current position as home (used when undocking from Settings).
pub fn remember_current_position(app: &AppHandle) {
    let st = app.state::<AppState>();
    let pos = st.island.lock().map(|i| i.pos).unwrap_or((0, 0));
    if let Ok(mut p) = st.persisted.lock() {
        p.home_x = Some(pos.0);
        p.home_y = Some(pos.1);
    }
    st.save_persisted();
}

pub fn start_drag(app: &AppHandle) -> Result<(), String> {
    if app.state::<AppState>().settings().dock_top {
        return Ok(());
    }
    let win = window(app).ok_or_else(|| "island window missing".to_string())?;
    win.start_dragging().map_err(util::err)
}

// ------------------------------------------------------------ hit testing

pub fn set_hit_rects(app: &AppHandle, rects: Vec<HitRect>) {
    let st = app.state::<AppState>();
    if let Ok(mut i) = st.island.lock() {
        i.rects = rects;
    };
}

/// Polls the cursor and toggles `set_ignore_cursor_events`, so only the pill
/// itself catches the mouse — the rest of the transparent window is click-through.
pub fn spawn_pointer_poller(app: AppHandle) {
    let _ = std::thread::Builder::new()
        .name("island-pointer".into())
        .spawn(move || {
            let mut last_ignore: Option<bool> = None;
            let mut last_inside = false;
            loop {
                let (rects, ghost, visible, pos, size, scale) = {
                    let st = app.state::<AppState>();
                    let guard = st.island.lock();
                    match guard {
                        Ok(i) => (i.rects.clone(), i.ghost, i.visible, i.pos, i.size, i.scale),
                        Err(_) => {
                            std::thread::sleep(Duration::from_millis(200));
                            continue;
                        }
                    }
                };

                let cursor = win::cursor_pos().or_else(|| {
                    app.cursor_position()
                        .ok()
                        .map(|p| (p.x.round() as i32, p.y.round() as i32))
                });
                let (inside, near) = match cursor {
                    Some((cx, cy)) => {
                        let lx = f64::from(cx - pos.0) / scale;
                        let ly = f64::from(cy - pos.1) / scale;
                        let inside = rects.iter().any(|r| r.contains(lx, ly));
                        let near = cx >= pos.0 - 80
                            && cx <= pos.0 + size.0 as i32 + 80
                            && cy >= pos.1 - 80
                            && cy <= pos.1 + size.1 as i32 + 80;
                        (inside, near)
                    }
                    None => (false, false),
                };

                let interactive = visible && inside && (!ghost || win::alt_down());
                let ignore = !interactive;
                if last_ignore != Some(ignore) {
                    if let Some(w) = window(&app) {
                        if w.set_ignore_cursor_events(ignore).is_ok() {
                            last_ignore = Some(ignore);
                        }
                    }
                }

                let report = visible && inside;
                if report != last_inside {
                    last_inside = report;
                    let _ = app.emit("island:pointer", PointerPayload { inside: report });
                }

                std::thread::sleep(Duration::from_millis(if near { 16 } else { 60 }));
            }
        });
}

// ------------------------------------------------------------ ghost & visibility

pub fn set_ghost(app: &AppHandle, on: bool) {
    let st = app.state::<AppState>();
    if let Ok(mut i) = st.island.lock() {
        i.ghost = on;
    };
    let _ = app.emit("island:ghost", FlagPayload { on });
}

pub fn toggle_ghost(app: &AppHandle) {
    let on = app
        .state::<AppState>()
        .island
        .lock()
        .map(|i| !i.ghost)
        .unwrap_or(false);
    set_ghost(app, on);
}

fn set_visible(app: &AppHandle, visible: bool) {
    let st = app.state::<AppState>();
    if let Ok(mut i) = st.island.lock() {
        i.visible = visible;
    };
    let _ = app.emit("island:visible", FlagPayload { on: visible });
}

pub fn show(app: &AppHandle) {
    if let Some(w) = window(app) {
        let _ = w.show();
        set_visible(app, true);
    }
}

pub fn hide(app: &AppHandle) {
    if let Some(w) = window(app) {
        let _ = w.hide();
        set_visible(app, false);
    }
}

pub fn toggle(app: &AppHandle) {
    let visible = app
        .state::<AppState>()
        .island
        .lock()
        .map(|i| i.visible)
        .unwrap_or(true);
    if visible {
        hide(app);
    } else {
        show(app);
    }
}

pub fn focus(app: &AppHandle) {
    if let Some(w) = window(app) {
        let _ = w.set_focus();
    }
}

/// Opens the island on a given screen (`quickadd`, `settings`, `expand`).
pub fn command(app: &AppHandle, cmd: &str) {
    show(app);
    if matches!(cmd, "quickadd" | "settings") {
        if app
            .state::<AppState>()
            .island
            .lock()
            .map(|i| i.ghost)
            .unwrap_or(false)
        {
            set_ghost(app, false);
        }
        focus(app);
    }
    let _ = app.emit(
        "island:command",
        CommandPayload {
            cmd: cmd.to_string(),
        },
    );
}

// ------------------------------------------------------------ global shortcuts

/// Ctrl+Alt+Space → quick-add reminder · Ctrl+Alt+N → ghost mode.
pub fn register_shortcuts(app: &AppHandle) {
    use tauri_plugin_global_shortcut::{
        Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState,
    };

    let quick = Shortcut::new(Some(Modifiers::CONTROL | Modifiers::ALT), Code::Space);
    let ghost = Shortcut::new(Some(Modifiers::CONTROL | Modifiers::ALT), Code::KeyN);

    let plugin = tauri_plugin_global_shortcut::Builder::new()
        .with_handler(move |app, shortcut, event| {
            if !matches!(event.state(), ShortcutState::Pressed) {
                return;
            }
            if shortcut == &quick {
                command(app, "quickadd");
            } else if shortcut == &ghost {
                toggle_ghost(app);
            }
        })
        .build();
    if let Err(e) = app.plugin(plugin) {
        eprintln!("[shortcut] plugin: {e}");
        return;
    }
    for sc in [quick, ghost] {
        if let Err(e) = app.global_shortcut().register(sc) {
            eprintln!("[shortcut] register failed: {e}");
        }
    }
}

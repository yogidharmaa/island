//! Now-playing provider via Windows Global System Media Transport Controls
//! (GSMTC). Works locally for Spotify, browsers (YouTube), Apple Musicâ€¦ â€”
//! no login, no API key. Publishes the `media` activity (split-island bubble).

use tauri::AppHandle;

pub fn spawn(app: AppHandle) {
    #[cfg(windows)]
    {
        let _ = std::thread::Builder::new()
            .name("island-media".into())
            .spawn(move || imp::run(app));
    }
    #[cfg(not(windows))]
    {
        let _ = app;
    }
}

/// `toggle` | `next` | `prev` on the current media session.
pub fn control(action: &str) -> Result<(), String> {
    #[cfg(windows)]
    {
        imp::control(action)
    }
    #[cfg(not(windows))]
    {
        let _ = action;
        Err("unsupported".into())
    }
}

/// `Spotify.exe` â†’ `Spotify`, `Microsoft.ZuneMusic_8wekyb3d8bbwe!Microsoft.ZuneMusic` â†’ `ZuneMusic`.
pub fn pretty_app_name(aumid: &str) -> String {
    let raw = aumid.rsplit(['\\', '/']).next().unwrap_or(aumid);
    let raw = raw.split('!').next().unwrap_or(raw);
    let raw = raw.split('_').next().unwrap_or(raw);
    let raw = raw
        .strip_suffix(".exe")
        .or_else(|| raw.strip_suffix(".EXE"))
        .unwrap_or(raw);
    let raw = raw.rsplit('.').next().unwrap_or(raw);
    match raw.to_lowercase().as_str() {
        "spotify" => "Spotify".into(),
        "chrome" => "Chrome".into(),
        "msedge" => "Edge".into(),
        "firefox" => "Firefox".into(),
        "zunemusic" => "Media Player".into(),
        "vlc" => "VLC".into(),
        _ => {
            let mut c = raw.chars();
            match c.next() {
                Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
                None => String::new(),
            }
        }
    }
}

#[cfg(windows)]
mod imp {
    use std::time::{Duration, Instant};

    use base64::engine::general_purpose::STANDARD;
    use base64::Engine;
    use serde_json::json;
    use tauri::{AppHandle, Manager};
    use windows::core::Interface;
    use windows_future::IAsyncOperation;
    use windows::Media::Control::{
        GlobalSystemMediaTransportControlsSessionManager as SessionManager,
        GlobalSystemMediaTransportControlsSessionPlaybackStatus as PlaybackStatus,
    };
    use windows::Storage::Streams::DataReader;

    use crate::activity::Activity;
    use crate::state::AppState;

    /// 100-ns ticks between 1601-01-01 and 1970-01-01.
    const EPOCH_DIFF_100NS: i64 = 116_444_736_000_000_000;
    /// Paused sessions leave the bubble after this long.
    const PAUSED_BUBBLE: Duration = Duration::from_secs(120);

    struct Snapshot {
        title: String,
        artist: String,
        album: String,
        app: String,
        playing: bool,
        position_ms: i64,
        duration_ms: i64,
        position_at: i64,
    }

    fn manager() -> windows::core::Result<SessionManager> {
        SessionManager::RequestAsync()?.join()
    }

    fn read(mgr: &SessionManager) -> Option<Snapshot> {
        let session = mgr.GetCurrentSession().ok()?;
        let props = session.TryGetMediaPropertiesAsync().ok()?.join().ok()?;
        let title = props
            .Title()
            .map(|h| h.to_string_lossy())
            .unwrap_or_default();
        if title.trim().is_empty() {
            return None;
        }
        let artist = props
            .Artist()
            .map(|h| h.to_string_lossy())
            .unwrap_or_default();
        let album = props
            .AlbumTitle()
            .map(|h| h.to_string_lossy())
            .unwrap_or_default();
        let app = session
            .SourceAppUserModelId()
            .map(|h| super::pretty_app_name(&h.to_string_lossy()))
            .unwrap_or_default();
        let playing = session
            .GetPlaybackInfo()
            .and_then(|p| p.PlaybackStatus())
            .map(|s| s == PlaybackStatus::Playing)
            .unwrap_or(false);
        let (position_ms, duration_ms, position_at) = match session.GetTimelineProperties() {
            Ok(t) => {
                let pos = t.Position().map(|p| p.Duration / 10_000).unwrap_or(0);
                let start = t.StartTime().map(|p| p.Duration / 10_000).unwrap_or(0);
                let end = t.EndTime().map(|p| p.Duration / 10_000).unwrap_or(0);
                let updated = t
                    .LastUpdatedTime()
                    .map(|d| (d.UniversalTime - EPOCH_DIFF_100NS) / 10_000)
                    .unwrap_or(0);
                ((pos - start).max(0), (end - start).max(0), updated)
            }
            Err(_) => (0, 0, 0),
        };
        Some(Snapshot {
            title,
            artist,
            album,
            app,
            playing,
            position_ms,
            duration_ms,
            position_at,
        })
    }

    /// Album art as a `data:` URL (â‰¤ 1.5 MB).
    fn thumbnail(mgr: &SessionManager) -> Option<String> {
        let session = mgr.GetCurrentSession().ok()?;
        let props = session.TryGetMediaPropertiesAsync().ok()?.join().ok()?;
        let reference = props.Thumbnail().ok()?;
        let stream = reference.OpenReadAsync().ok()?.join().ok()?;
        let size = stream.Size().ok()?;
        if size == 0 || size > 1_500_000 {
            return None;
        }
        let content_type = stream
            .ContentType()
            .map(|h| h.to_string_lossy())
            .ok()
            .filter(|c| c.starts_with("image/"))
            .unwrap_or_else(|| "image/png".to_string());
        let input = stream.GetInputStreamAt(0).ok()?;
        let reader = DataReader::CreateDataReader(&input).ok()?;
        let loaded = reader
            .LoadAsync(size as u32)
            .ok()?
            .cast::<IAsyncOperation<u32>>()
            .ok()?
            .join()
            .ok()?;
        let mut buf = vec![0u8; loaded as usize];
        reader.ReadBytes(&mut buf).ok()?;
        Some(format!(
            "data:{content_type};base64,{}",
            STANDARD.encode(&buf)
        ))
    }

    pub fn run(app: AppHandle) {
        let mut mgr: Option<SessionManager> = None;
        let mut last_track = String::new();
        let mut art: Option<String> = None;
        let mut paused_since: Option<Instant> = None;
        let mut failures = 0u32;

        loop {
            std::thread::sleep(Duration::from_millis(1000));
            let st = app.state::<AppState>();
            if !st.settings().media_enabled {
                st.bus.remove("media");
                mgr = None;
                last_track.clear();
                art = None;
                continue;
            }
            if mgr.is_none() {
                mgr = manager().ok();
            }
            let Some(m) = mgr.as_ref() else { continue };

            match read(m) {
                Some(snap) => {
                    failures = 0;
                    let key = format!("{}|{}|{}", snap.app, snap.title, snap.artist);
                    if key != last_track {
                        last_track = key;
                        art = thumbnail(m);
                    }
                    if snap.playing {
                        paused_since = None;
                    } else if paused_since.is_none() {
                        paused_since = Some(Instant::now());
                    }
                    let in_bubble =
                        snap.playing || paused_since.map_or(false, |t| t.elapsed() < PAUSED_BUBBLE);

                    let mut a = Activity::new(
                        "media",
                        "media",
                        if snap.playing { "playing" } else { "paused" },
                        &snap.title,
                    );
                    a.subtitle = if snap.artist.is_empty() {
                        None
                    } else {
                        Some(snap.artist.clone())
                    };
                    a.slot = if in_bubble {
                        "bubble".into()
                    } else {
                        "none".into()
                    };
                    a.priority = if snap.playing { 40 } else { 15 };
                    a.artwork = art.clone();
                    a.actions = vec!["prev".into(), "toggle".into(), "next".into()];
                    a.data = json!({
                        "artist": snap.artist,
                        "album": snap.album,
                        "app": snap.app,
                        "playing": snap.playing,
                        "positionMs": snap.position_ms,
                        "durationMs": snap.duration_ms,
                        "positionAt": snap.position_at,
                    });
                    st.bus.upsert(a);
                }
                None => {
                    failures += 1;
                    st.bus.remove("media");
                    last_track.clear();
                    art = None;
                    paused_since = None;
                    if failures > 30 {
                        // Re-acquire the manager now and then (e.g. after Explorer restarts).
                        mgr = None;
                        failures = 0;
                    }
                }
            }
        }
    }

    pub fn control(action: &str) -> Result<(), String> {
        let mgr = manager().map_err(|e| e.to_string())?;
        let session = mgr.GetCurrentSession().map_err(|e| e.to_string())?;
        let op = match action {
            "toggle" => session.TryTogglePlayPauseAsync(),
            "next" => session.TrySkipNextAsync(),
            "prev" => session.TrySkipPreviousAsync(),
            _ => return Err("unknown_action".into()),
        }
        .map_err(|e| e.to_string())?;
        op.join().map(|_| ()).map_err(|e| e.to_string())
    }
}


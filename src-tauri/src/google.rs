//! Google integration (opt-in): OAuth 2.0 PKCE with a loopback redirect,
//! read-only Calendar + Tasks polling, and calendar alerts on the island.
//!
//! Keep reminders are read through Google Tasks — the consumer Keep API is
//! enterprise-only and Keep reminders now live in Tasks.

use std::collections::HashSet;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::OnceLock;
use std::time::{Duration, Instant};

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use chrono::{DateTime, Local, NaiveDate};
use rand::RngCore;
use reqwest::{Client, StatusCode, Url};
use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use serde_json::json;
use sha2::{Digest, Sha256};
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_opener::OpenerExt;

use crate::activity::{windows_notify, Activity};
use crate::state::AppState;
use crate::{db, util, win};

const AUTH_URL: &str = "https://accounts.google.com/o/oauth2/v2/auth";
const TOKEN_URL: &str = "https://oauth2.googleapis.com/token";
const REVOKE_URL: &str = "https://oauth2.googleapis.com/revoke";
const USERINFO_URL: &str = "https://openidconnect.googleapis.com/v1/userinfo";
const EVENTS_URL: &str = "https://www.googleapis.com/calendar/v3/calendars/primary/events";
const TASKLISTS_URL: &str = "https://tasks.googleapis.com/tasks/v1/users/@me/lists";
const SCOPES: &str = "openid email https://www.googleapis.com/auth/calendar.events.readonly https://www.googleapis.com/auth/tasks.readonly";
const CRED_TARGET: &str = "Island/google-refresh-token";

const SYNC_INTERVAL_SECS: u64 = 180;
const MAX_BACKOFF_SECS: u64 = 300;

#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CalEvent {
    pub id: String,
    pub title: String,
    pub start: i64,
    pub end: i64,
    pub all_day: bool,
    pub location: Option<String>,
    pub link: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TaskItem {
    pub id: String,
    pub title: String,
    /// `YYYY-MM-DD` (Google Tasks only stores the date).
    pub due: Option<String>,
    pub list: String,
    pub overdue: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GoogleStatus {
    pub configured: bool,
    pub connected: bool,
    pub connecting: bool,
    pub email: Option<String>,
    pub last_sync: Option<i64>,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GoogleData {
    pub events: Vec<CalEvent>,
    pub tasks: Vec<TaskItem>,
}

#[derive(Default)]
pub struct GoogleState {
    pub access_token: Option<String>,
    pub access_expires: i64,
    pub email: Option<String>,
    pub connected: bool,
    pub connecting: bool,
    pub last_sync: Option<i64>,
    pub error: Option<String>,
    pub events: Vec<CalEvent>,
    pub tasks: Vec<TaskItem>,
    /// Calendar activities the user dismissed (`cal:<id>`).
    pub dismissed: HashSet<String>,
    /// `<id>#<stage>` already sent as a Windows notification.
    pub notified: HashSet<String>,
    pub backoff: u64,
}

impl GoogleState {
    pub fn load(conn: &Connection) -> Self {
        Self {
            connected: win::cred_read(CRED_TARGET).is_some(),
            email: db::kv_get(conn, "google_email"),
            ..Self::default()
        }
    }
}

// ------------------------------------------------------------------ JSON shapes

#[derive(Debug, Deserialize)]
struct TokenResp {
    access_token: String,
    #[serde(default)]
    expires_in: Option<i64>,
    #[serde(default)]
    refresh_token: Option<String>,
}

#[derive(Debug, Deserialize)]
struct UserInfo {
    #[serde(default)]
    email: Option<String>,
}

#[derive(Debug, Deserialize)]
struct EventsResp {
    #[serde(default)]
    items: Vec<GEvent>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct GEvent {
    id: String,
    #[serde(default)]
    summary: Option<String>,
    #[serde(default)]
    status: Option<String>,
    #[serde(default)]
    start: Option<GTime>,
    #[serde(default)]
    end: Option<GTime>,
    #[serde(default)]
    location: Option<String>,
    #[serde(default)]
    hangout_link: Option<String>,
    #[serde(default)]
    html_link: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct GTime {
    #[serde(default)]
    date_time: Option<String>,
    #[serde(default)]
    date: Option<String>,
}

#[derive(Debug, Deserialize)]
struct TaskListsResp {
    #[serde(default)]
    items: Vec<GTaskList>,
}

#[derive(Debug, Deserialize)]
struct GTaskList {
    id: String,
    #[serde(default)]
    title: Option<String>,
}

#[derive(Debug, Deserialize)]
struct TasksResp {
    #[serde(default)]
    items: Vec<GTask>,
}

#[derive(Debug, Deserialize)]
struct GTask {
    id: String,
    #[serde(default)]
    title: Option<String>,
    #[serde(default)]
    due: Option<String>,
    #[serde(default)]
    status: Option<String>,
}

// ------------------------------------------------------------------ helpers

fn http() -> &'static Client {
    static CLIENT: OnceLock<Client> = OnceLock::new();
    CLIENT.get_or_init(|| {
        Client::builder()
            .timeout(Duration::from_secs(20))
            .build()
            .unwrap_or_default()
    })
}

fn random_b64(bytes: usize) -> String {
    let mut buf = vec![0u8; bytes];
    rand::thread_rng().fill_bytes(&mut buf);
    URL_SAFE_NO_PAD.encode(&buf)
}

fn net_err(e: reqwest::Error) -> String {
    if e.is_timeout() || e.is_connect() {
        "network".to_string()
    } else {
        format!("http:{e}")
    }
}

fn client_credentials(app: &AppHandle) -> Result<(String, String), String> {
    let s = app.state::<AppState>().settings();
    if !s.google_configured() {
        return Err("missing_client".into());
    }
    Ok((s.google_client_id, s.google_client_secret))
}

pub fn status(app: &AppHandle) -> GoogleStatus {
    let st = app.state::<AppState>();
    let configured = st.settings().google_configured();
    let status = match st.google.lock() {
        Ok(g) => GoogleStatus {
            configured,
            connected: g.connected,
            connecting: g.connecting,
            email: g.email.clone(),
            last_sync: g.last_sync,
            error: g.error.clone(),
        },
        Err(_) => GoogleStatus {
            configured,
            connected: false,
            connecting: false,
            email: None,
            last_sync: None,
            error: Some("state".into()),
        },
    };
    status
}

pub fn emit_status(app: &AppHandle) {
    let s = status(app);
    let _ = app.emit("google:status", &s);
}

pub fn data(app: &AppHandle) -> GoogleData {
    let st = app.state::<AppState>();
    let settings = st.settings();
    let data = match st.google.lock() {
        Ok(g) => GoogleData {
            events: if settings.calendar_enabled {
                g.events.clone()
            } else {
                Vec::new()
            },
            tasks: if settings.tasks_enabled {
                g.tasks.clone()
            } else {
                Vec::new()
            },
        },
        Err(_) => GoogleData {
            events: Vec::new(),
            tasks: Vec::new(),
        },
    };
    data
}

fn emit_data(app: &AppHandle) {
    let d = data(app);
    let _ = app.emit("google:data", &d);
}

// ------------------------------------------------------------------ OAuth

/// Waits for Google to redirect the browser to our loopback listener.
fn wait_for_code(listener: TcpListener, expected_state: &str) -> Result<String, String> {
    listener.set_nonblocking(true).map_err(util::err)?;
    let deadline = Instant::now() + Duration::from_secs(240);
    loop {
        if Instant::now() > deadline {
            return Err("timeout".into());
        }
        match listener.accept() {
            Ok((mut stream, _)) => {
                let _ = stream.set_nonblocking(false);
                let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
                let mut buf = [0u8; 8192];
                let n = stream.read(&mut buf).unwrap_or(0);
                let request = String::from_utf8_lossy(&buf[..n]).to_string();
                let path = request
                    .lines()
                    .next()
                    .and_then(|l| l.split_whitespace().nth(1))
                    .unwrap_or("/")
                    .to_string();

                let (mut code, mut state, mut error) = (None, None, None);
                if let Ok(url) = Url::parse(&format!("http://127.0.0.1{path}")) {
                    for (k, v) in url.query_pairs() {
                        match k.as_ref() {
                            "code" => code = Some(v.into_owned()),
                            "state" => state = Some(v.into_owned()),
                            "error" => error = Some(v.into_owned()),
                            _ => {}
                        }
                    }
                }
                if code.is_none() && error.is_none() {
                    let _ = stream.write_all(
                        b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
                    );
                    continue;
                }
                let ok = error.is_none() && state.as_deref() == Some(expected_state);
                let body = if ok {
                    "<!doctype html><meta charset=utf-8><title>Island</title><body style=\"font-family:Segoe UI,sans-serif;background:#000;color:#f4f4f5;display:grid;place-items:center;height:100vh;margin:0\"><div style=\"text-align:center\"><div style=\"font-size:40px\">&#10003;</div><h2>Island terhubung ke Google</h2><p style=\"color:#a1a1aa\">Island is connected. You can close this tab.</p></div></body>"
                } else {
                    "<!doctype html><meta charset=utf-8><title>Island</title><body style=\"font-family:Segoe UI,sans-serif;background:#000;color:#f4f4f5;display:grid;place-items:center;height:100vh;margin:0\"><div style=\"text-align:center\"><h2>Login dibatalkan / gagal</h2><p style=\"color:#a1a1aa\">Sign-in was cancelled or failed. Return to Island and try again.</p></div></body>"
                };
                let response = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                    body.len(),
                    body
                );
                let _ = stream.write_all(response.as_bytes());
                let _ = stream.flush();

                if let Some(e) = error {
                    return Err(format!("denied:{e}"));
                }
                if !ok {
                    return Err("state_mismatch".into());
                }
                return code.ok_or_else(|| "no_code".to_string());
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                std::thread::sleep(Duration::from_millis(100));
            }
            Err(e) => return Err(util::err(e)),
        }
    }
}

async fn connect_inner(
    app: &AppHandle,
    client_id: &str,
    client_secret: &str,
) -> Result<(), String> {
    let verifier = random_b64(48);
    let challenge = URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()));
    let state_token = random_b64(16);

    let listener = TcpListener::bind("127.0.0.1:0").map_err(util::err)?;
    let port = listener.local_addr().map_err(util::err)?.port();
    let redirect = format!("http://127.0.0.1:{port}");

    let url = Url::parse_with_params(
        AUTH_URL,
        &[
            ("client_id", client_id),
            ("redirect_uri", redirect.as_str()),
            ("response_type", "code"),
            ("scope", SCOPES),
            ("code_challenge", challenge.as_str()),
            ("code_challenge_method", "S256"),
            ("state", state_token.as_str()),
            ("access_type", "offline"),
            ("prompt", "consent"),
        ],
    )
    .map_err(util::err)?;
    app.opener()
        .open_url(url.as_str(), None::<&str>)
        .map_err(util::err)?;

    let expected = state_token.clone();
    let code = tauri::async_runtime::spawn_blocking(move || wait_for_code(listener, &expected))
        .await
        .map_err(util::err)??;

    let resp = http()
        .post(TOKEN_URL)
        .form(&[
            ("code", code.as_str()),
            ("client_id", client_id),
            ("client_secret", client_secret),
            ("redirect_uri", redirect.as_str()),
            ("grant_type", "authorization_code"),
            ("code_verifier", verifier.as_str()),
        ])
        .send()
        .await
        .map_err(net_err)?;
    let status = resp.status();
    if !status.is_success() {
        let body = resp.text().await.unwrap_or_default();
        eprintln!("[google] token exchange failed: {status} {body}");
        return Err(format!("token_http_{}", status.as_u16()));
    }
    let token: TokenResp = resp.json().await.map_err(util::err)?;
    let refresh = token
        .refresh_token
        .clone()
        .ok_or_else(|| "no_refresh_token".to_string())?;
    win::cred_write(CRED_TARGET, &refresh)?;

    let email = match http()
        .get(USERINFO_URL)
        .bearer_auth(&token.access_token)
        .send()
        .await
    {
        Ok(r) if r.status().is_success() => r.json::<UserInfo>().await.ok().and_then(|u| u.email),
        _ => None,
    };

    let st = app.state::<AppState>();
    if let Ok(mut g) = st.google.lock() {
        g.access_token = Some(token.access_token.clone());
        g.access_expires = util::now_ms() + token.expires_in.unwrap_or(3600) * 1000;
        g.connected = true;
        g.email = email.clone();
        g.error = None;
        g.backoff = 0;
    }
    if let Some(e) = &email {
        if let Ok(conn) = st.db.lock() {
            let _ = db::kv_set(&conn, "google_email", e);
        }
    }
    st.bus.remove("google:reauth");
    Ok(())
}

/// Opens the browser for consent and waits (up to 4 minutes) for the redirect.
pub async fn connect(app: AppHandle) -> Result<GoogleStatus, String> {
    let (client_id, client_secret) = client_credentials(&app)?;
    {
        let st = app.state::<AppState>();
        if let Ok(mut g) = st.google.lock() {
            if g.connecting {
                return Err("busy".into());
            }
            g.connecting = true;
            g.error = None;
        };
    }
    emit_status(&app);

    let result = connect_inner(&app, &client_id, &client_secret).await;

    {
        let st = app.state::<AppState>();
        if let Ok(mut g) = st.google.lock() {
            g.connecting = false;
            if let Err(e) = &result {
                g.error = Some(e.clone());
            }
        };
        if result.is_ok() {
            st.google_wake.notify_one();
        }
    }
    emit_status(&app);
    result.map(|_| status(&app))
}

/// Forgets the account: revokes the token, clears the Credential Manager entry and caches.
pub async fn disconnect(app: AppHandle) -> Result<GoogleStatus, String> {
    if let Some(refresh) = win::cred_read(CRED_TARGET) {
        let _ = http()
            .post(REVOKE_URL)
            .form(&[("token", refresh.as_str())])
            .send()
            .await;
    }
    win::cred_delete(CRED_TARGET);
    {
        let st = app.state::<AppState>();
        if let Ok(mut g) = st.google.lock() {
            let dismissed = std::mem::take(&mut g.dismissed);
            *g = GoogleState::default();
            g.dismissed = dismissed;
        };
        if let Ok(conn) = st.db.lock() {
            let _ = db::kv_delete(&conn, "google_email");
        }
        st.bus.remove_prefix("cal:");
        st.bus.remove("google:reauth");
    }
    emit_status(&app);
    emit_data(&app);
    Ok(status(&app))
}

fn mark_reauth_needed(app: &AppHandle) {
    let st = app.state::<AppState>();
    win::cred_delete(CRED_TARGET);
    if let Ok(mut g) = st.google.lock() {
        g.connected = false;
        g.access_token = None;
        g.error = Some("reauth".into());
    };
    let now = util::now_ms();
    let mut a = Activity::new("google:reauth", "system", "reauth", "Google");
    a.priority = 70;
    a.popup = true;
    a.popup_key = now.to_string();
    a.actions = vec!["settings".into(), "dismiss".into()];
    st.bus.upsert(a);
}

/// Returns a valid access token, refreshing it with the stored refresh token.
async fn access_token(app: &AppHandle) -> Result<String, String> {
    {
        let st = app.state::<AppState>();
        let cached = st.google.lock().ok().and_then(|g| {
            if g.access_expires > util::now_ms() + 60_000 {
                g.access_token.clone()
            } else {
                None
            }
        });
        if let Some(t) = cached {
            return Ok(t);
        }
    }
    let refresh = win::cred_read(CRED_TARGET).ok_or_else(|| "not_connected".to_string())?;
    let (client_id, client_secret) = client_credentials(app)?;
    let resp = http()
        .post(TOKEN_URL)
        .form(&[
            ("client_id", client_id.as_str()),
            ("client_secret", client_secret.as_str()),
            ("refresh_token", refresh.as_str()),
            ("grant_type", "refresh_token"),
        ])
        .send()
        .await
        .map_err(net_err)?;
    let status = resp.status();
    if !status.is_success() {
        let body = resp.text().await.unwrap_or_default();
        if body.contains("invalid_grant") {
            mark_reauth_needed(app);
            return Err("reauth".into());
        }
        return Err(format!("token_http_{}", status.as_u16()));
    }
    let token: TokenResp = resp.json().await.map_err(util::err)?;
    let st = app.state::<AppState>();
    if let Ok(mut g) = st.google.lock() {
        g.access_token = Some(token.access_token.clone());
        g.access_expires = util::now_ms() + token.expires_in.unwrap_or(3600) * 1000;
    };
    Ok(token.access_token)
}

fn forget_access_token(app: &AppHandle) {
    if let Ok(mut g) = app.state::<AppState>().google.lock() {
        g.access_token = None;
        g.access_expires = 0;
    };
}

async fn get_json<T: serde::de::DeserializeOwned>(
    app: &AppHandle,
    url: &str,
    query: &[(&str, &str)],
) -> Result<T, String> {
    for attempt in 0..2 {
        let token = access_token(app).await?;
        let resp = http()
            .get(url)
            .query(query)
            .bearer_auth(&token)
            .send()
            .await
            .map_err(net_err)?;
        let status = resp.status();
        if status == StatusCode::UNAUTHORIZED && attempt == 0 {
            forget_access_token(app);
            continue;
        }
        if !status.is_success() {
            return Err(format!("api_http_{}", status.as_u16()));
        }
        return resp.json::<T>().await.map_err(util::err);
    }
    Err("unauthorized".into())
}

// ------------------------------------------------------------------ sync

fn parse_gtime(t: &GTime) -> Option<(i64, bool)> {
    if let Some(dt) = &t.date_time {
        return DateTime::parse_from_rfc3339(dt)
            .ok()
            .map(|d| (d.timestamp_millis(), false));
    }
    if let Some(d) = &t.date {
        let nd = NaiveDate::parse_from_str(d, "%Y-%m-%d").ok()?;
        return Some((util::day_start_ms(nd), true));
    }
    None
}

async fn fetch_events(app: &AppHandle) -> Result<Vec<CalEvent>, String> {
    let now = Local::now();
    let time_min = (now - chrono::Duration::hours(6)).to_rfc3339();
    // Agenda window: from 6 h ago to the end of the 7th day ahead.
    let end_tomorrow = util::day_start_ms(util::today() + chrono::Duration::days(8));
    let time_max = util::local_from_ms(end_tomorrow)
        .map(|d| d.to_rfc3339())
        .unwrap_or_else(|| (now + chrono::Duration::days(8)).to_rfc3339());
    let resp: EventsResp = get_json(
        app,
        EVENTS_URL,
        &[
            ("timeMin", time_min.as_str()),
            ("timeMax", time_max.as_str()),
            ("singleEvents", "true"),
            ("orderBy", "startTime"),
            ("maxResults", "250"),
        ],
    )
    .await?;

    let mut out = Vec::new();
    for ev in resp.items {
        if ev.status.as_deref() == Some("cancelled") {
            continue;
        }
        let (Some(start), Some(end)) = (
            ev.start.as_ref().and_then(parse_gtime),
            ev.end.as_ref().and_then(parse_gtime),
        ) else {
            continue;
        };
        out.push(CalEvent {
            id: ev.id,
            title: ev.summary.unwrap_or_else(|| "(no title)".into()),
            start: start.0,
            end: end.0,
            all_day: start.1,
            location: ev.location,
            link: ev.hangout_link.or(ev.html_link),
        });
    }
    out.sort_by_key(|e| e.start);
    Ok(out)
}

async fn fetch_tasks(app: &AppHandle) -> Result<Vec<TaskItem>, String> {
    let lists: TaskListsResp = get_json(app, TASKLISTS_URL, &[("maxResults", "20")]).await?;
    let today = util::today();
    let tomorrow_key = util::day_key(today + chrono::Duration::days(1));
    let today_key = util::day_key(today);
    let due_max = util::local_from_ms(util::day_start_ms(today + chrono::Duration::days(2)))
        .map(|d| d.to_rfc3339())
        .unwrap_or_default();

    let mut out = Vec::new();
    for list in lists.items {
        let url = format!(
            "https://tasks.googleapis.com/tasks/v1/lists/{}/tasks",
            list.id
        );
        let mut query: Vec<(&str, &str)> = vec![
            ("showCompleted", "false"),
            ("showHidden", "false"),
            ("maxResults", "250"),
        ];
        if !due_max.is_empty() {
            query.push(("dueMax", due_max.as_str()));
        }
        let tasks: TasksResp = get_json(app, &url, &query).await?;
        let list_name = list.title.clone().unwrap_or_default();
        for t in tasks.items {
            if t.status.as_deref() == Some("completed") {
                continue;
            }
            let Some(due) = t
                .due
                .as_ref()
                .map(|d| d.chars().take(10).collect::<String>())
            else {
                continue;
            };
            if due > tomorrow_key {
                continue;
            }
            let title = t.title.unwrap_or_default();
            if title.trim().is_empty() {
                continue;
            }
            out.push(TaskItem {
                id: t.id,
                title,
                overdue: due < today_key,
                due: Some(due),
                list: list_name.clone(),
            });
        }
    }
    out.sort_by(|a, b| a.due.cmp(&b.due).then_with(|| a.title.cmp(&b.title)));
    Ok(out)
}

async fn sync_once(app: &AppHandle) -> Result<(), String> {
    let settings = app.state::<AppState>().settings();
    let events = if settings.calendar_enabled {
        Some(fetch_events(app).await?)
    } else {
        None
    };
    let tasks = if settings.tasks_enabled {
        Some(fetch_tasks(app).await?)
    } else {
        None
    };
    {
        let st = app.state::<AppState>();
        if let Ok(mut g) = st.google.lock() {
            g.events = events.unwrap_or_default();
            g.tasks = tasks.unwrap_or_default();
            g.last_sync = Some(util::now_ms());
            g.error = None;
        };
    }
    emit_data(app);
    Ok(())
}

pub fn spawn(app: AppHandle) {
    let sync_app = app.clone();
    tauri::async_runtime::spawn(async move {
        let app = sync_app;
        tokio::time::sleep(Duration::from_secs(4)).await;
        loop {
            let (enabled, connected, backoff) = {
                let st = app.state::<AppState>();
                let s = st.settings();
                let (connected, backoff) = st
                    .google
                    .lock()
                    .map(|g| (g.connected, g.backoff))
                    .unwrap_or((false, 0));
                (s.calendar_enabled || s.tasks_enabled, connected, backoff)
            };
            let mut wait = if backoff > 0 {
                backoff
            } else {
                SYNC_INTERVAL_SECS
            };
            if enabled && connected {
                let result = sync_once(&app).await;
                {
                    let st = app.state::<AppState>();
                    if let Ok(mut g) = st.google.lock() {
                        match &result {
                            Ok(()) => g.backoff = 0,
                            Err(e) => {
                                g.backoff = (g.backoff.max(15) * 2).min(MAX_BACKOFF_SECS);
                                g.error = Some(e.clone());
                            }
                        }
                        wait = if g.backoff > 0 {
                            g.backoff
                        } else {
                            SYNC_INTERVAL_SECS
                        };
                    };
                }
                emit_status(&app);
            }
            let notified = {
                let st = app.state::<AppState>();
                tokio::time::timeout(Duration::from_secs(wait), st.google_wake.notified())
                    .await
                    .is_ok()
            };
            if notified {
                // Settings changed / manual sync: start from a clean slate.
                if let Ok(mut g) = app.state::<AppState>().google.lock() {
                    g.backoff = 0;
                };
            }
        }
    });

    tauri::async_runtime::spawn(async move {
        loop {
            check_calendar_alerts(&app);
            tokio::time::sleep(Duration::from_secs(10)).await;
        }
    });
}

pub fn sync_now(app: &AppHandle) {
    app.state::<AppState>().google_wake.notify_one();
}

/// Turns cached events into island activities: `soon` (lead time) then `start`.
fn check_calendar_alerts(app: &AppHandle) {
    let st = app.state::<AppState>();
    let settings = st.settings();
    let now = util::now_ms();
    let lead_ms = i64::from(settings.calendar_lead_minutes) * 60_000;
    let (events, dismissed) = match st.google.lock() {
        Ok(g) if g.connected => (g.events.clone(), g.dismissed.clone()),
        _ => (Vec::new(), HashSet::new()),
    };
    let quiet_island = st
        .island
        .lock()
        .map(|i| i.ghost || !i.visible)
        .unwrap_or(false);

    let mut active: HashSet<String> = HashSet::new();
    let mut to_notify: Vec<(String, String, String)> = Vec::new();
    if settings.calendar_enabled {
        for ev in events.iter().filter(|e| !e.all_day) {
            let show_until = (ev.start + 5 * 60_000).min(ev.end.max(ev.start + 60_000));
            if now < ev.start - lead_ms || now >= show_until {
                continue;
            }
            let id = format!("cal:{}", ev.id);
            if dismissed.contains(&id) {
                continue;
            }
            let stage = if now >= ev.start { "start" } else { "soon" };
            let mut a = Activity::new(&id, "calendar", stage, &ev.title);
            a.slot = "primary".into();
            a.priority = 90;
            a.popup = true;
            a.popup_key = stage.to_string();
            a.starts_at = Some(ev.start);
            a.ends_at = Some(ev.end);
            a.subtitle = ev.location.clone();
            a.actions = if ev.link.is_some() {
                vec!["open".into(), "dismiss".into()]
            } else {
                vec!["dismiss".into()]
            };
            a.data = json!({ "eventId": ev.id, "link": ev.link, "location": ev.location });
            st.bus.upsert(a);
            if quiet_island {
                to_notify.push((
                    format!("{}#{stage}", ev.id),
                    ev.title.clone(),
                    stage.to_string(),
                ));
            }
            active.insert(id);
        }
    }

    if !to_notify.is_empty() {
        let fresh: Vec<(String, String, String)> = match st.google.lock() {
            Ok(mut g) => to_notify
                .into_iter()
                .filter(|(key, _, _)| g.notified.insert(key.clone()))
                .collect(),
            Err(_) => Vec::new(),
        };
        let en = settings.language == "en";
        for (_, title, stage) in fresh {
            let body = match (stage.as_str(), en) {
                ("start", true) => "Starting now",
                ("start", false) => "Dimulai sekarang",
                (_, true) => "Starting soon",
                (_, false) => "Segera dimulai",
            };
            windows_notify(app, &title, body);
        }
    }

    for a in st.bus.snapshot() {
        if a.id.starts_with("cal:") && !active.contains(&a.id) {
            st.bus.remove(&a.id);
        }
    }
}

/// "Dismiss" on a calendar activity: hide it until the event is over.
pub fn dismiss(app: &AppHandle, id: &str) {
    let st = app.state::<AppState>();
    if let Ok(mut g) = st.google.lock() {
        g.dismissed.insert(id.to_string());
    };
    st.bus.remove(id);
}

/// Opens the meeting / event link of a calendar activity.
pub fn open_event(app: &AppHandle, id: &str) -> Result<(), String> {
    let st = app.state::<AppState>();
    let link = st.bus.get(id).and_then(|a| {
        a.data
            .get("link")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string())
    });
    if let Some(link) = link {
        if link.starts_with("https://") {
            app.opener()
                .open_url(link, None::<&str>)
                .map_err(util::err)?;
        }
    }
    Ok(())
}

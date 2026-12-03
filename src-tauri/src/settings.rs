//! User preferences, persisted as JSON in the `kv` table.

use serde::{Deserialize, Serialize};

pub const SPEED_UNITS: [&str; 4] = ["KB/s", "MB/s", "Kbps", "Mbps"];

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    // Island & startup
    pub language: String,
    pub hover_expand: bool,
    pub dock_top: bool,
    pub splash_enabled: bool,
    pub launch_at_login: bool,
    // Speed alerts
    pub alert_pulse: bool,
    pub alert_popup: bool,
    pub down_warn_val: f64,
    pub down_warn_unit: String,
    pub up_warn_val: f64,
    pub up_warn_unit: String,
    // Reminders
    pub reminder_windows_notify: bool,
    pub snooze_minutes: u32,
    // Google integration (opt-in)
    pub google_client_id: String,
    pub google_client_secret: String,
    pub calendar_enabled: bool,
    pub tasks_enabled: bool,
    pub calendar_lead_minutes: u32,
    // Media (local Windows GSMTC)
    pub media_enabled: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            language: "id".into(),
            hover_expand: true,
            dock_top: true,
            splash_enabled: true,
            launch_at_login: false,
            alert_pulse: true,
            alert_popup: true,
            down_warn_val: 5.0,
            down_warn_unit: "MB/s".into(),
            up_warn_val: 2.0,
            up_warn_unit: "MB/s".into(),
            reminder_windows_notify: true,
            snooze_minutes: 10,
            google_client_id: String::new(),
            google_client_secret: String::new(),
            calendar_enabled: true,
            tasks_enabled: true,
            calendar_lead_minutes: 10,
            media_enabled: true,
        }
    }
}

impl Settings {
    /// Clamps and normalises values coming from disk or from the UI.
    pub fn sanitize(mut self) -> Self {
        if self.language != "en" {
            self.language = "id".into();
        }
        if !SPEED_UNITS.contains(&self.down_warn_unit.as_str()) {
            self.down_warn_unit = "MB/s".into();
        }
        if !SPEED_UNITS.contains(&self.up_warn_unit.as_str()) {
            self.up_warn_unit = "MB/s".into();
        }
        if !(self.down_warn_val.is_finite() && self.down_warn_val > 0.0) {
            self.down_warn_val = 5.0;
        }
        if !(self.up_warn_val.is_finite() && self.up_warn_val > 0.0) {
            self.up_warn_val = 2.0;
        }
        self.snooze_minutes = self.snooze_minutes.clamp(1, 240);
        self.calendar_lead_minutes = self.calendar_lead_minutes.clamp(1, 120);
        self.google_client_id = self.google_client_id.trim().to_string();
        self.google_client_secret = self.google_client_secret.trim().to_string();
        self
    }

    pub fn unit_bytes(unit: &str) -> f64 {
        match unit {
            "KB/s" => 1024.0,
            "Kbps" => 1000.0 / 8.0,
            "Mbps" => 1_000_000.0 / 8.0,
            _ => 1024.0 * 1024.0, // MB/s
        }
    }

    pub fn down_threshold(&self) -> f64 {
        self.down_warn_val * Self::unit_bytes(&self.down_warn_unit)
    }

    pub fn up_threshold(&self) -> f64 {
        self.up_warn_val * Self::unit_bytes(&self.up_warn_unit)
    }

    pub fn google_configured(&self) -> bool {
        !self.google_client_id.is_empty() && !self.google_client_secret.is_empty()
    }
}

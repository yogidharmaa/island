//! Small shared helpers: local time, day keys, error mapping.

use chrono::{DateTime, Local, NaiveDate, TimeZone, Timelike};

/// Current time as unix milliseconds.
pub fn now_ms() -> i64 {
    Local::now().timestamp_millis()
}

/// Local day key (`YYYY-MM-DD`) and local hour (0–23) for "now".
pub fn day_hour_now() -> (String, u32) {
    let n = Local::now();
    (n.format("%Y-%m-%d").to_string(), n.hour())
}

/// Today's local date.
pub fn today() -> NaiveDate {
    Local::now().date_naive()
}

/// `YYYY-MM-DD` for a date.
pub fn day_key(d: NaiveDate) -> String {
    d.format("%Y-%m-%d").to_string()
}

/// Unix milliseconds -> local date-time.
pub fn local_from_ms(ms: i64) -> Option<DateTime<Local>> {
    Local.timestamp_millis_opt(ms).single()
}

/// Local midnight of `d` as unix milliseconds.
pub fn day_start_ms(d: NaiveDate) -> i64 {
    d.and_hms_opt(0, 0, 0)
        .and_then(|ndt| ndt.and_local_timezone(Local).earliest())
        .map(|dt| dt.timestamp_millis())
        .unwrap_or(0)
}

/// Turns any displayable error into the `String` errors our commands return.
pub fn err<E: std::fmt::Display>(e: E) -> String {
    e.to_string()
}

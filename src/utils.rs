use chrono::Local;
use std::time::{SystemTime, UNIX_EPOCH};

pub fn format_system_time(time: SystemTime) -> String {
    let duration = time.duration_since(UNIX_EPOCH).unwrap_or_default();
    let secs = duration.as_secs() as i64;

    if let Some(datetime) = chrono::DateTime::from_timestamp(secs, 0) {
        let local_time = datetime.with_timezone(&Local);
        local_time.format("%Y-%m-%d %H:%M").to_string()
    } else {
        "Invalid date".to_string()
    }
}

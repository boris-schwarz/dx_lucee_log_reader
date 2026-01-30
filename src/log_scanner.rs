use std::fs::{self, File};
use std::io::BufReader;
use std::path::{Path, PathBuf};
use std::time::SystemTime;
use walkdir::WalkDir;

#[derive(Clone, PartialEq)]
pub struct LogFile {
    pub path: PathBuf,
    pub modified: SystemTime,
}

/// Log severity levels
#[derive(Debug, Clone, PartialEq, Default)]
pub enum LogSeverity {
    #[default]
    Info,
    Error,
    Warn,
    Debug,
    Trace,
    Fatal,
}

impl LogSeverity {
    pub fn from_str(s: &str) -> Self {
        match s.to_uppercase().as_str() {
            "INFO" => LogSeverity::Info,
            "ERROR" => LogSeverity::Error,
            "WARN" | "WARNING" => LogSeverity::Warn,
            "DEBUG" => LogSeverity::Debug,
            "TRACE" => LogSeverity::Trace,
            "FATAL" => LogSeverity::Fatal,
            _ => LogSeverity::Info,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            LogSeverity::Info => "INFO",
            LogSeverity::Error => "ERROR",
            LogSeverity::Warn => "WARN",
            LogSeverity::Debug => "DEBUG",
            LogSeverity::Trace => "TRACE",
            LogSeverity::Fatal => "FATAL",
        }
    }
}

/// Simple date/time struct
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DateTime {
    pub year: u16,
    pub month: u8,
    pub day: u8,
    pub hour: u8,
    pub minute: u8,
    pub second: u8,
}

impl PartialOrd for DateTime {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for DateTime {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        (self.year, self.month, self.day, self.hour, self.minute, self.second)
            .cmp(&(other.year, other.month, other.day, other.hour, other.minute, other.second))
    }
}

impl DateTime {
    /// Parse date from MM/DD/YYYY format and time from HH:MM:SS format
    pub fn parse(date_str: &str, time_str: &str) -> Option<Self> {
        let date_parts: Vec<&str> = date_str.split('/').collect();
        let time_parts: Vec<&str> = time_str.split(':').collect();

        if date_parts.len() != 3 || time_parts.len() != 3 {
            return None;
        }

        Some(DateTime {
            month: date_parts[0].parse().ok()?,
            day: date_parts[1].parse().ok()?,
            year: date_parts[2].parse().ok()?,
            hour: time_parts[0].parse().ok()?,
            minute: time_parts[1].parse().ok()?,
            second: time_parts[2].parse().ok()?,
        })
    }

    pub fn format(&self) -> String {
        format!(
            "{:04}-{:02}-{:02} {:02}:{:02}:{:02}",
            self.year, self.month, self.day, self.hour, self.minute, self.second
        )
    }
}

/// Represents a single log entry from a Lucee log file
#[derive(Debug, Clone, PartialEq)]
pub struct LogEntry {
    /// Log severity level
    pub severity: LogSeverity,
    /// Thread ID that generated the log entry
    pub thread_id: String,
    /// Timestamp of the log entry
    pub timestamp: DateTime,
    /// Application or component name
    pub application: String,
    /// The log message (may contain stack traces for errors)
    pub message: String,
}

/// Parse a Lucee log file and return all log entries
pub fn parse_log_file(path: &PathBuf) -> Result<Vec<LogEntry>, String> {
    let file = File::open(path).map_err(|e| format!("Failed to open file: {}", e))?;
    let reader = BufReader::new(file);

    let mut csv_reader = csv::ReaderBuilder::new()
        .has_headers(true)
        .flexible(true)
        .from_reader(reader);

    let mut entries = Vec::new();

    for result in csv_reader.records() {
        let record = match result {
            Ok(r) => r,
            Err(e) => {
                // Skip malformed records but continue parsing
                eprintln!("Warning: Skipping malformed record: {}", e);
                continue;
            }
        };

        // Expected columns: Severity, ThreadID, Date, Time, Application, Message
        if record.len() < 6 {
            continue;
        }

        let severity = LogSeverity::from_str(&record[0]);
        let thread_id = record[1].to_string();
        let date_str = &record[2];
        let time_str = &record[3];
        let application = record[4].to_string();
        let message = record[5].to_string();

        let timestamp = DateTime::parse(date_str, time_str).unwrap_or_default();

        entries.push(LogEntry {
            severity,
            thread_id,
            timestamp,
            application,
            message,
        });
    }

    Ok(entries)
}

/// Searches for "WEB-INF/lucee/logs" folder within the provided path or its subdirectories.
/// Returns all matching paths found.
pub fn find_lucee_log_folders(base_path: &str) -> Vec<PathBuf> {
    let base = Path::new(base_path);
    if !base.exists() || !base.is_dir() {
        return Vec::new();
    }

    let target_suffix: PathBuf = ["WEB-INF", "lucee", "logs"].iter().collect();

    WalkDir::new(base)
        .follow_links(true)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| e.file_type().is_dir())
        .filter(|e| e.path().ends_with(&target_suffix))
        .map(|e| e.path().to_path_buf())
        .collect()
}

/// Lists all *.log files in the given folder, ordered by last modified date (newest first).
pub fn list_log_files(folder: &PathBuf) -> Vec<LogFile> {
    let Ok(entries) = fs::read_dir(folder) else {
        return Vec::new();
    };

    let mut log_files: Vec<LogFile> = entries
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| p.is_file() && p.extension().is_some_and(|ext| ext == "log"))
        .filter_map(|p| {
            let modified = p.metadata().ok()?.modified().ok()?;
            Some(LogFile { path: p, modified })
        })
        .collect();

    log_files.sort_by(|a, b| b.modified.cmp(&a.modified));
    log_files
}

mod log_scanner;
mod utils;

use dioxus::desktop::{Config, WindowBuilder};
use dioxus::prelude::*;
use regex::Regex;
use std::path::PathBuf;

const FAVICON: Asset = asset!("/assets/favicon.ico");
const MAIN_CSS: Asset = asset!("/assets/main.css");
const TAILWIND_CSS: Asset = asset!("/assets/tailwind.css");
const ICON: Asset = asset!("/assets/icon.png");

fn main() {
    // 1. Define a safe location for data (AppData/Local)
    let data_dir = dirs::data_local_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("DxLuceeLogReader"); // Your app name here

    // 2. Create the Desktop Config
    let config = Config::new()
        .with_data_directory(&data_dir)
        .with_window(WindowBuilder::new().with_title("Lucee Log Reader"));

    // 3. Launch using LaunchBuilder (Standard for Dioxus 0.5+)
    LaunchBuilder::new().with_cfg(config).launch(App);
}

#[component]
fn App() -> Element {
    let folder_path = use_signal(|| String::new());
    let mut selected_file: Signal<Option<PathBuf>> = use_signal(|| None);
    let log_folders = use_resource(move || {
        let path = folder_path();
        async move {
            if path.is_empty() {
                return Vec::new();
            }
            log_scanner::find_lucee_log_folders(&path)
        }
    });

    rsx! {
        document::Link { rel: "icon", href: FAVICON }
        document::Link { rel: "stylesheet", href: MAIN_CSS }
        document::Link { rel: "stylesheet", href: TAILWIND_CSS }
        div { class: "flex items-center gap-4 mb-4",
            img {
                src: ICON,
                alt: "Lucee Log Reader",
                class: "w-[89px] h-[89px]",
            }
            div { class: "flex-1",
                Hero {}
                if selected_file().is_none() {
                    FolderSelector { path: folder_path }
                }
            }
        }
        if let Some(file) = selected_file() {
            LogViewer { file, on_back: move |_| selected_file.set(None) }
        } else {
            match log_folders() {
                Some(folders) => rsx! {
                    for folder in folders {
                        LogList { folder, selected_file }
                    }
                },
                None => rsx! {
                    div { class: "flex items-center gap-2 mt-4 text-gray-500 dark:text-gray-400",
                        div { class: "w-5 h-5 border-2 border-gray-300 dark:border-gray-600 border-t-blue-500 rounded-full animate-spin" }
                        span { "Searching for Lucee log folders..." }
                    }
                },
            }
        }
    }
}

#[component]
pub fn Hero() -> Element {
    rsx! {
        div { class: "mb-4",
            h1 { class: "text-2xl font-bold tracking-tight", "Lucee Log Reader" }
        }
    }
}

#[component]
fn FolderSelector(mut path: Signal<String>) -> Element {
    let open_folder_dialog = move |_| {
        if let Some(folder) = rfd::FileDialog::new().pick_folder() {
            *path.write() = folder.display().to_string();
        }
    };

    rsx! {
        div { class: "w-full flex gap-2",
            input {
                class: "flex-1 px-3 py-2 border border-gray-300 rounded",
                r#type: "text",
                placeholder: "Enter folder path...",
                value: "{path}",
                oninput: move |e| *path.write() = e.value(),
            }
            button {
                class: "px-4 py-2 bg-blue-500 text-white rounded hover:bg-blue-600",
                onclick: open_folder_dialog,
                "Browse..."
            }
        }
    }
}

#[component]
fn LogList(folder: PathBuf, mut selected_file: Signal<Option<PathBuf>>) -> Element {
    let mut refresh_trigger = use_signal(|| 0u32);
    let folder_for_memo = folder.clone();
    let log_files = use_memo(move || {
        let _ = refresh_trigger();
        log_scanner::list_log_files(&folder_for_memo)
    });

    rsx! {
        div { class: "mt-4",
            div { class: "flex items-center gap-2 mb-2",
                button {
                    class: "px-2 py-1 text-xs bg-gray-200 dark:bg-gray-700 rounded hover:bg-gray-300 dark:hover:bg-gray-600",
                    onclick: move |_| refresh_trigger.set(refresh_trigger() + 1),
                    "↻"
                }
                h3 { class: "text-sm font-medium text-gray-600 dark:text-gray-400",
                    {folder.to_string_lossy().to_string()}
                }
            }
            ul { class: "space-y-1",
                for file in log_files() {
                    {
                        let file_path = file.path.clone();
                        rsx! {
                            li {
                                class: "px-3 py-2 bg-gray-100 dark:bg-gray-800 rounded hover:bg-gray-200 dark:hover:bg-gray-700 cursor-pointer flex justify-between items-center",
                                onclick: move |_| selected_file.set(Some(file_path.clone())),
                                span {
                                    {
                                        file.path
                                            .file_name()
                                            .map(|n| n.to_string_lossy().to_string())
                                            .unwrap_or_default()
                                    }
                                }
                                span { class: "text-sm text-gray-500 dark:text-gray-400",
                                    {utils::format_system_time(file.modified)}
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn LogViewer(file: PathBuf, on_back: EventHandler<()>) -> Element {
    let filename = file
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default();
    let entries = use_resource(move || {
        let file_path = file.clone();
        async move {
            log_scanner::parse_log_file(&file_path).map(|mut logs| {
                logs.sort_by(|a, b| b.timestamp.cmp(&a.timestamp));
                logs
            })
        }
    });

    rsx! {
        div { class: "flex flex-col h-full",
            div { class: "flex items-center gap-4 mb-4",
                button {
                    class: "px-3 py-1 bg-gray-200 dark:bg-gray-700 rounded hover:bg-gray-300 dark:hover:bg-gray-600",
                    onclick: move |_| on_back.call(()),
                    "← Back"
                }
                h2 { class: "text-lg font-medium", {filename} }
            }
            match entries() {
                Some(Ok(logs)) => rsx! {
                    div { class: "text-sm text-gray-500 dark:text-gray-400 mb-2", {format!("{} entries", logs.len())} }
                    div { class: "flex-1 overflow-auto space-y-2",
                        for entry in logs {
                            LogEntryRow { entry }
                        }
                    }
                },
                Some(Err(e)) => rsx! {
                    div { class: "p-4 bg-red-100 dark:bg-red-900 text-red-700 dark:text-red-300 rounded",
                        "Error parsing log file: {e}"
                    }
                },
                None => rsx! {
                    div { class: "flex items-center gap-2 mt-4 text-gray-500 dark:text-gray-400",
                        div { class: "w-5 h-5 border-2 border-gray-300 dark:border-gray-600 border-t-blue-500 rounded-full animate-spin" }
                        span { "Loading log file..." }
                    }
                },
            }
        }
    }
}

#[component]
fn LogEntryRow(entry: log_scanner::LogEntry) -> Element {
    let mut expanded = use_signal(|| false);

    let severity_class = match entry.severity {
        log_scanner::LogSeverity::Error => {
            "bg-red-100 dark:bg-red-900/30 border-l-4 border-red-500"
        }
        log_scanner::LogSeverity::Warn => {
            "bg-yellow-100 dark:bg-yellow-900/30 border-l-4 border-yellow-500"
        }
        log_scanner::LogSeverity::Fatal => {
            "bg-red-200 dark:bg-red-900/50 border-l-4 border-red-700"
        }
        _ => "bg-gray-50 dark:bg-gray-800 border-l-4 border-gray-300 dark:border-gray-600",
    };

    let severity_badge_class = match entry.severity {
        log_scanner::LogSeverity::Error => "bg-red-500 text-white",
        log_scanner::LogSeverity::Warn => "bg-yellow-500 text-black",
        log_scanner::LogSeverity::Fatal => "bg-red-700 text-white",
        log_scanner::LogSeverity::Debug => "bg-purple-500 text-white",
        log_scanner::LogSeverity::Trace => "bg-gray-500 text-white",
        _ => "bg-blue-500 text-white",
    };

    let chevron = if expanded() { "▼" } else { "▶" };
    let message_preview: String = entry
        .message
        .lines()
        .next()
        .unwrap_or("")
        .chars()
        .take(100)
        .collect();

    rsx! {
        div { class: "rounded {severity_class}",
            div {
                class: "p-3 flex items-center gap-2 flex-wrap cursor-pointer select-none",
                onclick: move |_| expanded.set(!expanded()),
                span { class: "text-xs text-gray-400 dark:text-gray-500", {chevron} }
                span { class: "px-2 py-0.5 text-xs font-medium rounded {severity_badge_class}",
                    {entry.severity.as_str()}
                }
                span { class: "text-xs font-semibold text-gray-500 dark:text-gray-400",
                    {entry.timestamp.format()}
                }
                span { class: "text-xs text-gray-400 dark:text-gray-500",
                    {format!("[{}]", entry.thread_id)}
                }
                span { class: "text-xs font-medium text-gray-600 dark:text-gray-300",
                    {entry.application.clone()}
                }
                if !expanded() {
                    span { class: "text-xs text-gray-500 dark:text-gray-400 truncate flex-1",
                        {message_preview}
                    }
                }
            }
            if expanded() {
                StackTraceMessage {
                    message: entry.message.clone(),
                    severity: entry.severity.clone(),
                }
            }
        }
    }
}

#[component]
fn StackTraceMessage(message: String, severity: log_scanner::LogSeverity) -> Element {
    // Split into first line and rest
    let (first_line, rest) = message
        .split_once('\n')
        .map(|(f, r)| (f.to_string(), Some(r.to_string())))
        .unwrap_or((message.clone(), None));

    let first_line_class = match severity {
        log_scanner::LogSeverity::Error => "text-red-600 dark:text-red-400 font-bold",
        log_scanner::LogSeverity::Warn => "text-yellow-600 dark:text-yellow-400 font-bold",
        log_scanner::LogSeverity::Fatal => "text-red-700 dark:text-red-300 font-bold",
        log_scanner::LogSeverity::Debug => "text-purple-600 dark:text-purple-400 font-bold",
        log_scanner::LogSeverity::Trace => "text-gray-600 dark:text-gray-400 font-bold",
        _ => "text-blue-600 dark:text-blue-400 font-bold",
    };

    // Regex to match .cfm and .cfc file paths ending with :linenum or )
    let cfm_pattern = Regex::new(r"(\S*\.(?:cfm|cfc)(?::\d+|\)))").unwrap();

    // Process the rest of the message for cfm/cfc highlighting
    let segments: Vec<(String, bool)> = if let Some(ref rest_text) = rest {
        let mut segs = Vec::new();
        let mut last_end = 0;

        for cap in cfm_pattern.find_iter(rest_text) {
            if cap.start() > last_end {
                segs.push((rest_text[last_end..cap.start()].to_string(), false));
            }
            segs.push((cap.as_str().to_string(), true));
            last_end = cap.end();
        }

        if last_end < rest_text.len() {
            segs.push((rest_text[last_end..].to_string(), false));
        }
        segs
    } else {
        Vec::new()
    };

    rsx! {
        pre { class: "px-3 pb-3 text-sm font-mono whitespace-pre-wrap break-words text-gray-800 dark:text-gray-200",
            span { class: "{first_line_class}", {first_line} }
            if rest.is_some() {
                "\n"
                for (text , is_cfm) in segments {
                    if is_cfm {
                        span { class: "text-blue-600 dark:text-blue-400 font-semibold",
                            {text}
                        }
                    } else {
                        {text}
                    }
                }
            }
        }
    }
}

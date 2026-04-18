use gtk::gio::prelude::AppInfoExt;
use gtk::gio::AppInfo;
use std::env;
use std::fs;
use std::path::PathBuf;

const MAX_RECENT_LAUNCHES: usize = 8;

#[derive(Clone, PartialEq, Eq)]
pub enum RecentEntry {
    Shell(String),
    App(String),
}

pub fn load_recent_entries() -> Vec<RecentEntry> {
    let Some(path) = history_path() else {
        return Vec::new();
    };
    let Ok(contents) = fs::read_to_string(path) else {
        return Vec::new();
    };

    contents
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .filter_map(parse_recent_entry)
        .take(MAX_RECENT_LAUNCHES)
        .collect()
}

pub fn record_recent_command(command: &str, recent: &mut Vec<RecentEntry>) {
    let trimmed = command.trim();
    if !trimmed.is_empty() {
        record_recent_entry(RecentEntry::Shell(trimmed.to_string()), recent);
    }
}

pub fn record_recent_app(app_info: &AppInfo, recent: &mut Vec<RecentEntry>) {
    if let Some(app_id) = app_info.id() {
        record_recent_entry(RecentEntry::App(app_id.to_string()), recent);
        return;
    }

    let executable = app_info.executable().to_string_lossy().into_owned();
    record_recent_command(&executable, recent);
}

fn record_recent_entry(entry: RecentEntry, recent: &mut Vec<RecentEntry>) {
    recent.retain(|existing| existing != &entry);
    recent.insert(0, entry);
    if recent.len() > MAX_RECENT_LAUNCHES {
        recent.truncate(MAX_RECENT_LAUNCHES);
    }

    let Some(path) = history_path() else {
        return;
    };
    let Some(parent) = path.parent() else {
        return;
    };
    if fs::create_dir_all(parent).is_ok() {
        let body = recent.iter().map(serialize_recent_entry).collect::<Vec<_>>().join("\n");
        let _ = fs::write(path, format!("{body}\n"));
    }
}

fn parse_recent_entry(line: &str) -> Option<RecentEntry> {
    if let Some(value) = line.strip_prefix("app\t") {
        return Some(RecentEntry::App(value.to_string()));
    }
    if let Some(value) = line.strip_prefix("sh\t") {
        return Some(RecentEntry::Shell(value.to_string()));
    }
    Some(RecentEntry::Shell(line.to_string()))
}

fn serialize_recent_entry(entry: &RecentEntry) -> String {
    match entry {
        RecentEntry::Shell(command) => format!("sh\t{command}"),
        RecentEntry::App(app_id) => format!("app\t{app_id}"),
    }
}

fn history_path() -> Option<PathBuf> {
    let base_dir = env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .or_else(|| env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/state")))?;

    Some(base_dir.join("xp-spotlight").join("recent-commands.txt"))
}

use std::env;
use std::fs;
use std::path::PathBuf;

const MAX_RECENT_COMMANDS: usize = 8;

pub fn load_recent_commands() -> Vec<String> {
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
        .map(ToOwned::to_owned)
        .take(MAX_RECENT_COMMANDS)
        .collect()
}

pub fn record_recent_command(command: &str, recent: &mut Vec<String>) {
    let trimmed = command.trim();
    if trimmed.is_empty() {
        return;
    }

    recent.retain(|entry| entry != trimmed);
    recent.insert(0, trimmed.to_string());
    if recent.len() > MAX_RECENT_COMMANDS {
        recent.truncate(MAX_RECENT_COMMANDS);
    }

    let Some(path) = history_path() else {
        return;
    };
    let Some(parent) = path.parent() else {
        return;
    };
    if fs::create_dir_all(parent).is_err() {
        return;
    }

    let _ = fs::write(path, format!("{}\n", recent.join("\n")));
}

fn history_path() -> Option<PathBuf> {
    let base_dir = env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .or_else(|| env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/state")))?;

    Some(base_dir.join("xp-spotlight").join("recent-commands.txt"))
}

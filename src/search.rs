use std::collections::BTreeSet;
use std::env;
use std::fs;
use std::os::unix::fs::PermissionsExt;

#[derive(Clone, Debug)]
pub struct LauncherItem {
    pub title: String,
    pub subtitle: String,
    pub command: String,
    pub icon_name: &'static str,
}

pub fn scan_path_commands() -> Vec<String> {
    let mut names = BTreeSet::new();

    for directory in env::var_os("PATH")
        .as_deref()
        .map(env::split_paths)
        .into_iter()
        .flatten()
    {
        let Ok(entries) = fs::read_dir(directory) else {
            continue;
        };

        for entry in entries.flatten() {
            let Ok(metadata) = entry.metadata() else {
                continue;
            };

            if !metadata.is_file() || metadata.permissions().mode() & 0o111 == 0 {
                continue;
            }

            if let Some(name) = entry.file_name().to_str() {
                names.insert(name.to_string());
            }
        }
    }

    names.into_iter().collect()
}

pub fn build_results(query: &str, catalog: &[String], recent: &[String]) -> Vec<LauncherItem> {
    let trimmed = query.trim();
    if trimmed.is_empty() {
        return default_results(catalog, recent);
    }

    let token = trimmed.split_whitespace().next().unwrap_or_default();
    let token_lower = token.to_ascii_lowercase();
    let mut items = vec![primary_item(trimmed, token, catalog)];

    for command in recent_matches(trimmed, recent) {
        items.push(LauncherItem {
            title: command.clone(),
            subtitle: "Recent command".into(),
            command,
            icon_name: "system-run",
        });
    }

    let mut prefix_matches = Vec::new();
    let mut contains_matches = Vec::new();
    for name in catalog {
        let lowered = name.to_ascii_lowercase();
        if lowered.starts_with(&token_lower) {
            prefix_matches.push(name.clone());
        } else if lowered.contains(&token_lower) {
            contains_matches.push(name.clone());
        }
    }

    for name in prefix_matches
        .into_iter()
        .chain(contains_matches)
        .filter(|name| name != token)
        .take(6)
    {
        items.push(LauncherItem {
            title: name.clone(),
            subtitle: "Launch from PATH".into(),
            command: name,
            icon_name: "application-x-executable",
        });
    }

    items
}

fn primary_item(trimmed: &str, token: &str, catalog: &[String]) -> LauncherItem {
    if catalog.iter().any(|name| name == token) && token == trimmed {
        return LauncherItem {
            title: token.into(),
            subtitle: "Executable found in PATH".into(),
            command: token.into(),
            icon_name: "application-x-executable",
        };
    }

    LauncherItem {
        title: format!("Run \"{trimmed}\""),
        subtitle: "Shell command".into(),
        command: trimmed.into(),
        icon_name: "system-run",
    }
}

fn default_results(catalog: &[String], recent: &[String]) -> Vec<LauncherItem> {
    let mut items = recent
        .iter()
        .take(5)
        .map(|command| LauncherItem {
            title: command.clone(),
            subtitle: "Recent command".into(),
            command: command.clone(),
            icon_name: "system-run",
        })
        .collect::<Vec<_>>();

    let preferred = [
        "xfce4-terminal",
        "thunar",
        "firefox",
        "mousepad",
        "xfce4-appfinder",
        "code",
        "chromium",
    ];

    for command in preferred {
        let already_added = items.iter().any(|item| item.command == command);
        if !already_added && catalog.iter().any(|entry| entry == command) {
            items.push(LauncherItem {
                title: command.into(),
                subtitle: "Ready to launch".into(),
                command: command.into(),
                icon_name: "application-x-executable",
            });
        }
    }

    if items.is_empty() {
        items.push(LauncherItem {
            title: "Run a command".into(),
            subtitle: "Start typing to launch something from PATH".into(),
            command: String::new(),
            icon_name: "system-search",
        });
    }

    items
}

fn recent_matches(query: &str, recent: &[String]) -> Vec<String> {
    let query_lower = query.to_ascii_lowercase();
    recent
        .iter()
        .filter(|command| command.to_ascii_lowercase().contains(&query_lower))
        .filter(|command| command.as_str() != query)
        .take(4)
        .cloned()
        .collect()
}

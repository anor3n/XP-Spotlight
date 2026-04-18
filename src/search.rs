use crate::app_index::InstalledApp;
use crate::history::RecentEntry;
use crate::matcher::rank_text;
use gtk::gio::prelude::AppInfoExt;
use gtk::gio::{AppInfo, Icon};
use std::collections::BTreeSet;
use std::env;
use std::fs;
use std::os::unix::fs::PermissionsExt;

#[derive(Clone)]
pub enum LaunchTarget {
    None,
    Shell(String),
    App(AppInfo),
}

#[derive(Clone)]
pub struct LauncherItem {
    pub title: String,
    pub subtitle: String,
    pub icon: Option<Icon>,
    pub fallback_icon: &'static str,
    pub launch: LaunchTarget,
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

pub fn build_results(
    query: &str,
    commands: &[String],
    apps: &[InstalledApp],
    recent: &[RecentEntry],
    show_shell_command: bool,
) -> Vec<LauncherItem> {
    let trimmed = query.trim();
    if trimmed.is_empty() {
        return default_results(commands, apps, recent);
    }
    let token = trimmed.split_whitespace().next().unwrap_or_default();
    let token_lower = token.to_ascii_lowercase();
    let query_lower = trimmed.to_ascii_lowercase();
    let mut items = Vec::new();
    let exact_item = primary_item(trimmed, commands, apps);
    if show_shell_command {
        items.push(run_shell_item(trimmed));
    }
    if !matches!(exact_item.launch, LaunchTarget::Shell(_)) {
        items.push(exact_item);
    }

    for app in app_matches(&query_lower, apps).take(6) {
        if app.name.eq_ignore_ascii_case(trimmed) {
            continue;
        }
        items.push(app_item(app));
    }
    for command in command_matches(&token_lower, commands).take(6) {
        if command == token {
            continue;
        }
        items.push(shell_item(command.clone(), "Launch from PATH", "application-x-executable"));
    }

    for item in recent_matches(trimmed, recent, apps).into_iter().take(4) {
        items.push(item);
    }
    if items.is_empty() {
        items.push(run_shell_item(trimmed));
    }
    items
}

fn primary_item(trimmed: &str, commands: &[String], apps: &[InstalledApp]) -> LauncherItem {
    if let Some(app) = apps.iter().find(|app| app.name.eq_ignore_ascii_case(trimmed)) {
        return app_item(app);
    }
    if commands.iter().any(|name| name == trimmed) && !trimmed.contains(' ') {
        return shell_item(
            trimmed.to_string(),
            "Executable found in PATH",
            "application-x-executable",
        );
    }
    run_shell_item(trimmed)
}

fn default_results(commands: &[String], apps: &[InstalledApp], recent: &[RecentEntry]) -> Vec<LauncherItem> {
    let mut items = recent
        .iter()
        .take(5)
        .filter_map(|entry| recent_item(entry, apps))
        .collect::<Vec<_>>();
    let preferred_commands = [
        "xfce4-terminal",
        "thunar",
        "firefox",
        "mousepad",
        "xfce4-appfinder",
        "code",
        "chromium",
    ];
    for command in preferred_commands {
        let already_added = items.iter().any(|item| item.shell_command() == Some(command));
        if !already_added && commands.iter().any(|entry| entry == command) {
            items.push(shell_item(
                command.to_string(),
                "Ready to launch",
                "application-x-executable",
            ));
        }
    }
    for app in apps.iter().take(4) {
        let app_id = app.app_info.id().map(|id| id.to_string());
        let already_added = items.iter().any(|item| item.app_id() == app_id);
        if !already_added {
            items.push(app_item(app));
        }
    }
    if items.is_empty() {
        items.push(LauncherItem {
            title: "Run a command".into(),
            subtitle: "Start typing to search applications or PATH commands".into(),
            icon: None,
            fallback_icon: "system-search",
            launch: LaunchTarget::None,
        });
    }
    items
}

fn recent_matches(query: &str, recent: &[RecentEntry], apps: &[InstalledApp]) -> Vec<LauncherItem> {
    let query_lower = query.to_ascii_lowercase();
    recent
        .iter()
        .filter_map(|entry| recent_item(entry, apps))
        .filter(|item| recent_match(item, query, &query_lower))
        .collect()
}

fn app_matches<'a>(query_lower: &'a str, apps: &'a [InstalledApp]) -> impl Iterator<Item = &'a InstalledApp> {
    let mut ranked = apps
        .iter()
        .filter_map(|app| rank_app(query_lower, app).map(|score| (score, app.name.len(), app)))
        .collect::<Vec<_>>();
    ranked.sort_by(|left, right| right.0.cmp(&left.0).then(left.1.cmp(&right.1)).then(left.2.name.cmp(&right.2.name)));
    ranked.into_iter().map(|(_, _, app)| app)
}

fn command_matches<'a>(token_lower: &'a str, commands: &'a [String]) -> impl Iterator<Item = &'a String> {
    let mut ranked = commands
        .iter()
        .filter_map(|name| rank_text(token_lower, name).map(|score| (score, name.len(), name)))
        .collect::<Vec<_>>();
    ranked.sort_by(|left, right| right.0.cmp(&left.0).then(left.1.cmp(&right.1)).then(left.2.cmp(right.2)));
    ranked.into_iter().map(|(_, _, name)| name)
}

fn app_item(app: &InstalledApp) -> LauncherItem {
    LauncherItem {
        title: app.name.clone(),
        subtitle: app.subtitle.clone(),
        icon: app.icon.clone(),
        fallback_icon: "application-x-executable",
        launch: LaunchTarget::App(app.app_info.clone()),
    }
}

fn run_shell_item(command: &str) -> LauncherItem {
    LauncherItem {
        title: format!("Run \"{command}\""),
        subtitle: "Shell command".into(),
        icon: None,
        fallback_icon: "system-run",
        launch: LaunchTarget::Shell(command.to_string()),
    }
}

fn shell_item(command: String, subtitle: &str, fallback_icon: &'static str) -> LauncherItem {
    LauncherItem {
        title: command.clone(),
        subtitle: subtitle.into(),
        icon: None,
        fallback_icon,
        launch: LaunchTarget::Shell(command),
    }
}

fn recent_item(entry: &RecentEntry, apps: &[InstalledApp]) -> Option<LauncherItem> {
    match entry {
        RecentEntry::Shell(command) => Some(shell_item(command.clone(), "Recent command", "system-run")),
        RecentEntry::App(app_id) => find_app(apps, app_id).map(recent_app_item),
    }
}

fn recent_app_item(app: &InstalledApp) -> LauncherItem {
    LauncherItem {
        subtitle: "Recent application".into(),
        ..app_item(app)
    }
}

fn recent_match(item: &LauncherItem, query: &str, query_lower: &str) -> bool {
    match &item.launch {
        LaunchTarget::Shell(command) => command != query && command.to_ascii_lowercase().contains(query_lower),
        LaunchTarget::App(app) => app
            .id()
            .and_then(|id| Some(id.to_string()))
            .and_then(|id| Some(find_app_text(&app.display_name(), &id)))
            .is_some_and(|text| text.contains(query_lower)),
        LaunchTarget::None => false,
    }
}

trait LauncherItemMeta {
    fn shell_command(&self) -> Option<&str>;
    fn app_id(&self) -> Option<String>;
}

impl LauncherItemMeta for LauncherItem {
    fn shell_command(&self) -> Option<&str> {
        match &self.launch {
            LaunchTarget::Shell(command) => Some(command),
            _ => None,
        }
    }

    fn app_id(&self) -> Option<String> {
        match &self.launch {
            LaunchTarget::App(app) => app.id().map(|id| id.to_string()),
            _ => None,
        }
    }
}

fn find_app<'a>(apps: &'a [InstalledApp], app_id: &str) -> Option<&'a InstalledApp> {
    apps.iter().find(|app| app.app_info.id().as_deref() == Some(app_id))
}

fn find_app_text(name: &str, app_id: &str) -> String {
    format!("{} {}", name.to_ascii_lowercase(), app_id.to_ascii_lowercase())
}

fn rank_app(query: &str, app: &InstalledApp) -> Option<i32> {
    rank_text(query, &app.name).map(|score| score + 100).or_else(|| app.searchable_text.contains(query).then_some(150))
}

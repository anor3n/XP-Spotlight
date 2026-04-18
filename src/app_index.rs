use gtk::gio::prelude::AppInfoExt;
use gtk::gio::{AppInfo, Icon};
use std::collections::BTreeSet;

#[derive(Clone)]
pub struct InstalledApp {
    pub name: String,
    pub subtitle: String,
    pub searchable_text: String,
    pub app_info: AppInfo,
    pub icon: Option<Icon>,
}

pub fn scan_installed_apps() -> Vec<InstalledApp> {
    let mut seen = BTreeSet::new();
    let mut apps = Vec::new();

    for app_info in AppInfo::all() {
        let Some(app) = build_installed_app(app_info) else {
            continue;
        };

        let key = app
            .app_info
            .id()
            .map(|id| id.to_string())
            .unwrap_or_else(|| format!("{}|{}", app.name, app.subtitle));
        if seen.insert(key) {
            apps.push(app);
        }
    }

    apps.sort_by(|left, right| left.name.to_lowercase().cmp(&right.name.to_lowercase()));
    apps
}

fn build_installed_app(app_info: AppInfo) -> Option<InstalledApp> {
    if !app_info.should_show() {
        return None;
    }

    let name = app_info.display_name().to_string();
    if name.trim().is_empty() {
        return None;
    }

    let executable = app_info.executable().to_string_lossy().into_owned();
    let app_id = app_info.id().map(|id| id.to_string()).unwrap_or_default();
    let subtitle = if executable.is_empty() {
        "Installed application".to_string()
    } else {
        executable.clone()
    };

    Some(InstalledApp {
        searchable_text: format!(
            "{} {} {}",
            name.to_ascii_lowercase(),
            executable.to_ascii_lowercase(),
            app_id.to_ascii_lowercase()
        ),
        name,
        subtitle,
        icon: app_info.icon(),
        app_info,
    })
}

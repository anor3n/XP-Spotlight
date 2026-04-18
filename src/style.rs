use gtk::prelude::CssProviderExt;
use gtk::{CssProvider, StyleContext};

const WINDOW_CSS: &str = r#"
window {
    background-color: rgba(0, 0, 0, 0);
    background-image: none;
}

#launcher-window {
    background-color: rgba(0, 0, 0, 0);
    background-image: none;
    box-shadow: none;
}

#surface {
    background-image: linear-gradient(to bottom, #f6f4e6, #f0e6c3);
    border-radius: 24px;
    border: 2px solid rgba(225, 238, 255, 0.9);
    box-shadow: 0 18px 48px rgba(6, 24, 72, 0.55);
}

#titlebar {
    background-image: linear-gradient(to bottom, #5a8ee8, #2e5fbc 60%, #18439a);
    border-top-left-radius: 22px;
    border-top-right-radius: 22px;
    border-bottom: 1px solid rgba(8, 31, 96, 0.85);
    padding: 10px 12px;
}

#search-slot {
    min-width: 60px;
    min-height: 60px;
    background-image: linear-gradient(to bottom, #3974dd, #1f54b3);
    border-radius: 12px 0 0 12px;
    border: 1px solid rgba(239, 246, 255, 0.55);
}

#search-slot image {
    color: white;
}

#query-entry {
    background: white;
    color: #1b1f26;
    border-radius: 0 12px 12px 0;
    border: 1px solid rgba(74, 109, 181, 0.95);
    padding: 6px 12px;
    font: 800 24px "Trebuchet MS", "Tahoma", sans-serif;
}

#query-entry selection {
    background: #2f61c0;
    color: white;
}

#results-shell {
    background-image: linear-gradient(to bottom, rgba(253, 251, 240, 0.98), rgba(246, 238, 205, 0.98));
    border-bottom-left-radius: 22px;
    border-bottom-right-radius: 22px;
    padding: 10px 14px 14px;
}

#results-frame,
#results-list,
#results-list row {
    background: transparent;
    border: none;
    padding: 0;
}

#results-list row:selected {
    background-image: linear-gradient(to bottom, #4b7bd8, #2554b2);
    border-radius: 8px;
}

#results-list row:selected label {
    color: white;
}

.result-card {
    padding: 12px;
}

.result-card.primary {
    padding: 10px 12px;
}

.result-icon {
    margin-right: 12px;
}

.result-title {
    color: #1d3992;
    font: 700 18px "Trebuchet MS", "Tahoma", sans-serif;
}

.result-subtitle {
    color: rgba(34, 52, 102, 0.8);
    font: 400 12px "Tahoma", sans-serif;
    margin-top: 2px;
}

.primary .result-title {
    font-size: 20px;
}
"#;

pub fn install_css() {
    let provider = CssProvider::new();
    if provider.load_from_data(WINDOW_CSS.as_bytes()).is_err() {
        return;
    }

    if let Some(screen) = gdk::Screen::default() {
        StyleContext::add_provider_for_screen(
            &screen,
            &provider,
            gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
    }
}

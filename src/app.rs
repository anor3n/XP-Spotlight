use crate::search::{LauncherItem, build_results, scan_path_commands};
use crate::style::install_css;
use crate::widgets::{build_footer_row, build_result_row};
use gdk::keys::constants;
use gtk::glib::Propagation;
use gtk::prelude::*;
use gtk::{
    Align, Application, ApplicationWindow, Box as GtkBox, Button, Entry, IconSize, Image, Label,
    ListBox, Orientation, PolicyType, ReliefStyle, ScrolledWindow, SelectionMode, Separator,
    WindowPosition,
};
use std::cell::RefCell;
use std::process::Command;
use std::rc::Rc;

const APP_ID: &str = "com.lenar.xfce_xp_launcher";

#[derive(Clone)]
struct AppState {
    window: ApplicationWindow,
    entry: Entry,
    listbox: ListBox,
    status_label: Label,
    catalog: Rc<Vec<String>>,
    items: Rc<RefCell<Vec<LauncherItem>>>,
}

pub fn run() {
    let app = Application::builder().application_id(APP_ID).build();
    app.connect_activate(build_ui);
    app.run();
}

fn build_ui(app: &Application) {
    install_css();

    let window = ApplicationWindow::builder()
        .application(app)
        .title("XP Spotlight")
        .default_width(920)
        .default_height(500)
        .resizable(false)
        .build();
    window.set_widget_name("launcher-window");
    window.set_app_paintable(true);
    window.set_position(WindowPosition::CenterAlways);
    window.set_decorated(false);
    window.set_skip_taskbar_hint(true);
    window.set_skip_pager_hint(true);
    window.set_keep_above(true);
    window.stick();
    if let Some(screen) = gdk::Screen::default() {
        if let Some(visual) = screen.rgba_visual() {
            window.set_visual(Some(&visual));
        }
    }

    let surface = GtkBox::new(Orientation::Vertical, 0);
    surface.set_widget_name("surface");
    surface.set_margin_top(10);
    surface.set_margin_bottom(10);
    surface.set_margin_start(10);
    surface.set_margin_end(10);
    window.add(&surface);

    let entry = Entry::new();
    let listbox = ListBox::new();
    let status_label = Label::new(None);
    let close_button = Button::with_label("×");

    build_titlebar(&surface, &entry, &close_button);
    build_results_panel(&surface, &listbox, &status_label);

    let state = AppState {
        window: window.clone(),
        entry: entry.clone(),
        listbox: listbox.clone(),
        status_label: status_label.clone(),
        catalog: Rc::new(scan_path_commands()),
        items: Rc::new(RefCell::new(Vec::new())),
    };

    connect_events(&state, &close_button);
    refresh_results(&state);

    window.show_all();
    window.present();
    entry.grab_focus();
}

fn build_titlebar(surface: &GtkBox, entry: &Entry, close_button: &Button) {
    let titlebar = GtkBox::new(Orientation::Horizontal, 0);
    titlebar.set_widget_name("titlebar");
    surface.pack_start(&titlebar, false, false, 0);

    let search_slot = GtkBox::new(Orientation::Horizontal, 0);
    search_slot.set_widget_name("search-slot");
    search_slot.set_halign(Align::Start);
    search_slot.set_valign(Align::Center);
    search_slot.pack_start(
        &Image::from_icon_name(Some("system-search"), IconSize::Dialog),
        true,
        true,
        0,
    );
    titlebar.pack_start(&search_slot, false, false, 0);

    entry.set_widget_name("query-entry");
    entry.set_placeholder_text(Some("Run a command"));
    entry.set_hexpand(true);
    titlebar.pack_start(entry, true, true, 0);

    close_button.set_widget_name("close-button");
    close_button.set_relief(ReliefStyle::None);
    titlebar.pack_start(close_button, false, false, 0);
}

fn build_results_panel(surface: &GtkBox, listbox: &ListBox, status_label: &Label) {
    let results_shell = GtkBox::new(Orientation::Vertical, 0);
    results_shell.set_widget_name("results-shell");
    surface.pack_start(&results_shell, true, true, 0);

    let scroller = ScrolledWindow::new(None::<&gtk::Adjustment>, None::<&gtk::Adjustment>);
    scroller.set_widget_name("results-frame");
    scroller.set_policy(PolicyType::Never, PolicyType::Automatic);
    scroller.set_min_content_height(296);
    results_shell.pack_start(&scroller, true, true, 0);

    listbox.set_widget_name("results-list");
    listbox.set_selection_mode(SelectionMode::Single);
    listbox.set_activate_on_single_click(false);
    scroller.add(listbox);

    status_label.set_widget_name("status-label");
    status_label.set_xalign(0.0);
    results_shell.pack_start(status_label, false, false, 0);

    let separator = Separator::new(Orientation::Horizontal);
    separator.style_context().add_class("footer-separator");
    results_shell.pack_start(&separator, false, false, 0);

    results_shell.pack_start(&build_footer_row("system-run", "Press Enter to run the highlighted command"), false, false, 0);
    results_shell.pack_start(
        &build_footer_row(
            "preferences-desktop-keyboard-shortcuts",
            "Bind this launcher in XFCE Keyboard settings for Spotlight-style access",
        ),
        false,
        false,
        0,
    );
}

fn connect_events(state: &AppState, close_button: &Button) {
    let entry_state = state.clone();
    state.entry.connect_changed(move |_| refresh_results(&entry_state));

    let key_state = state.clone();
    state
        .entry
        .connect_key_press_event(move |_, event| handle_keypress(&key_state, event));

    let list_state = state.clone();
    state.listbox.connect_row_activated(move |_, row| {
        launch_selected(&list_state, Some(row.index()));
    });

    let window = state.window.clone();
    close_button.connect_clicked(move |_| window.close());

    let focus_state = state.clone();
    state.window.connect_focus_out_event(move |_, _| {
        focus_state.window.close();
        Propagation::Proceed
    });

    let escape_state = state.clone();
    state.window.connect_key_press_event(move |_, event| {
        if event.keyval() == constants::Escape {
            escape_state.window.close();
            return Propagation::Stop;
        }

        Propagation::Proceed
    });
}

fn handle_keypress(state: &AppState, event: &gdk::EventKey) -> Propagation {
    match event.keyval() {
        constants::Down => {
            shift_selection(&state.listbox, 1);
            Propagation::Stop
        }
        constants::Up => {
            shift_selection(&state.listbox, -1);
            Propagation::Stop
        }
        constants::Return | constants::KP_Enter => {
            launch_selected(state, None);
            Propagation::Stop
        }
        constants::Escape => {
            state.window.close();
            Propagation::Stop
        }
        _ => Propagation::Proceed,
    }
}

fn refresh_results(state: &AppState) {
    for child in state.listbox.children() {
        state.listbox.remove(&child);
    }

    let results = build_results(&state.entry.text(), &state.catalog);
    *state.items.borrow_mut() = results.clone();

    for (index, item) in results.iter().enumerate() {
        state.listbox.add(&build_result_row(item, index == 0));
    }

    state.listbox.show_all();
    if let Some(row) = state.listbox.row_at_index(0) {
        state.listbox.select_row(Some(&row));
    }

    let message = if state.entry.text().trim().is_empty() {
        "Type a command, then use the arrow keys or press Enter."
    } else {
        "Enter runs the selected result. Escape dismisses the launcher."
    };
    state.status_label.set_text(message);
}
fn shift_selection(listbox: &ListBox, delta: i32) {
    let row_count = listbox.children().len() as i32;
    if row_count == 0 {
        return;
    }

    let current = listbox.selected_row().map(|row| row.index()).unwrap_or(0);
    let next = (current + delta).clamp(0, row_count - 1);
    if let Some(row) = listbox.row_at_index(next) {
        listbox.select_row(Some(&row));
        row.grab_focus();
    }
}

fn launch_selected(state: &AppState, explicit_index: Option<i32>) {
    let index = explicit_index
        .or_else(|| state.listbox.selected_row().map(|row| row.index()))
        .unwrap_or(0);

    let Some(item) = state.items.borrow().get(index as usize).cloned() else {
        return;
    };
    if item.command.is_empty() {
        return;
    }

    if Command::new("sh").arg("-lc").arg(&item.command).spawn().is_ok() {
        state.window.close();
    } else {
        state.status_label.set_text("Failed to run the selected command.");
    }
}

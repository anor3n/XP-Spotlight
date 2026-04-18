use crate::app_index::{InstalledApp, scan_installed_apps};
use crate::history::{RecentEntry, load_recent_entries, record_recent_app, record_recent_command};
use crate::ipc::{notify_running_instance, start_show_server};
use crate::search::{LaunchTarget, LauncherItem, build_results, scan_path_commands};
use crate::style::install_css;
use crate::widgets::build_result_row;
use gdk::keys::constants;
use gtk::gio::prelude::{AppInfoExt, ApplicationExtManual};
use gtk::glib::{ControlFlow, MainContext, Priority, Propagation};
use gtk::prelude::*;
use gtk::{
    Align, Application, ApplicationWindow, Box as GtkBox, Entry, IconSize, Image, ListBox,
    Orientation, PolicyType, ScrolledWindow, SelectionMode, WindowPosition,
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
    commands: Rc<Vec<String>>,
    apps: Rc<Vec<InstalledApp>>,
    items: Rc<RefCell<Vec<LauncherItem>>>,
    recent: Rc<RefCell<Vec<RecentEntry>>>,
    ctrl_down: Rc<RefCell<bool>>,
}

#[allow(deprecated)]
pub fn run() {
    if notify_running_instance() { return; }
    let (sender, receiver) = MainContext::channel::<()>(Priority::default());
    start_show_server(sender);
    let app = Application::builder().application_id(APP_ID).build();
    let _hold = app.hold();
    let state = Rc::new(RefCell::new(None::<AppState>));
    {
        let state = state.clone();
        app.connect_activate(move |app| activate(app, &state));
    }
    {
        let state = state.clone();
        receiver.attach(None, move |_| {
            if let Some(existing) = state.borrow().as_ref() {
                toggle_launcher(existing);
            }
            ControlFlow::Continue
        });
    }
    app.run();
}

fn activate(app: &Application, state: &Rc<RefCell<Option<AppState>>>) {
    if let Some(existing) = state.borrow().as_ref() {
        toggle_launcher(existing);
        return;
    }

    let created = build_ui(app);
    show_launcher(&created);
    *state.borrow_mut() = Some(created);
}

fn build_ui(app: &Application) -> AppState {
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
    build_titlebar(&surface, &entry);
    build_results_panel(&surface, &listbox);
    let state = AppState {
        window: window.clone(),
        entry: entry.clone(),
        listbox: listbox.clone(),
        commands: Rc::new(scan_path_commands()),
        apps: Rc::new(scan_installed_apps()),
        items: Rc::new(RefCell::new(Vec::new())),
        recent: Rc::new(RefCell::new(load_recent_entries())),
        ctrl_down: Rc::new(RefCell::new(false)),
    };
    connect_events(&state);
    state
}

fn build_titlebar(surface: &GtkBox, entry: &Entry) {
    let titlebar = GtkBox::new(Orientation::Horizontal, 0);
    titlebar.set_widget_name("titlebar");
    surface.pack_start(&titlebar, false, false, 0);

    let search_slot = GtkBox::new(Orientation::Horizontal, 0);
    search_slot.set_widget_name("search-slot");
    search_slot.set_halign(Align::Start);
    search_slot.set_valign(Align::Center);
    search_slot.pack_start(&Image::from_icon_name(Some("system-search"), IconSize::Dialog), true, true, 0);
    titlebar.pack_start(&search_slot, false, false, 0);
    entry.set_widget_name("query-entry");
    entry.set_placeholder_text(Some("Run an application or command"));
    entry.set_hexpand(true);
    titlebar.pack_start(entry, true, true, 0);
}

fn build_results_panel(surface: &GtkBox, listbox: &ListBox) {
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
}

fn connect_events(state: &AppState) {
    let entry_state = state.clone();
    state.entry.connect_changed(move |_| refresh_results(&entry_state));
    let key_state = state.clone();
    state.entry.connect_key_press_event(move |_, event| handle_keypress(&key_state, event));
    let ctrl_press_state = state.clone();
    state.entry.connect_key_press_event(move |_, event| handle_modifier_press(&ctrl_press_state, event));
    let ctrl_release_state = state.clone();
    state.entry.connect_key_release_event(move |_, event| handle_modifier_release(&ctrl_release_state, event));
    let list_state = state.clone();
    state.listbox.connect_row_activated(move |_, row| launch_selected(&list_state, Some(row.index())));
    let focus_state = state.clone();
    state.window.connect_focus_out_event(move |_, _| {
        hide_launcher(&focus_state);
        Propagation::Proceed
    });
    let delete_state = state.clone();
    state.window.connect_delete_event(move |_, _| {
        hide_launcher(&delete_state);
        Propagation::Stop
    });
    let hide_state = state.clone();
    state.window.connect_hide(move |_| {
        *hide_state.ctrl_down.borrow_mut() = false;
        hide_state.entry.set_text("");
    });
    let escape_state = state.clone();
    state.window.connect_key_press_event(move |_, event| {
        if event.keyval() == constants::Escape {
            hide_launcher(&escape_state);
            return Propagation::Stop;
        }
        Propagation::Proceed
    });
}

fn handle_keypress(state: &AppState, event: &gdk::EventKey) -> Propagation {
    match event.keyval() {
        constants::Down => { shift_selection(state, 1); Propagation::Stop }
        constants::Up => { shift_selection(state, -1); Propagation::Stop }
        constants::Return | constants::KP_Enter => { launch_selected(state, None); Propagation::Stop }
        constants::Escape => { hide_launcher(state); Propagation::Stop }
        _ => Propagation::Proceed,
    }
}

fn handle_modifier_press(state: &AppState, event: &gdk::EventKey) -> Propagation {
    handle_modifier_change(state, event, true)
}

fn handle_modifier_release(state: &AppState, event: &gdk::EventKey) -> Propagation {
    handle_modifier_change(state, event, false)
}

fn handle_modifier_change(state: &AppState, event: &gdk::EventKey, pressed: bool) -> Propagation {
    if matches!(event.keyval(), constants::Control_L | constants::Control_R) {
        let mut changed = false;
        {
            let mut ctrl_down = state.ctrl_down.borrow_mut();
            if *ctrl_down != pressed {
                *ctrl_down = pressed;
                changed = true;
            }
        }
        if changed {
            refresh_results(state);
        }
    }
    Propagation::Proceed
}

fn show_launcher(state: &AppState) {
    *state.ctrl_down.borrow_mut() = false;
    state.entry.set_text("");
    refresh_results(state);
    state.window.show_all();
    state.window.present();
    state.entry.grab_focus();
}

fn hide_launcher(state: &AppState) {
    state.window.hide();
}

fn toggle_launcher(state: &AppState) {
    if state.window.is_visible() { hide_launcher(state); } else { show_launcher(state); }
}

fn refresh_results(state: &AppState) {
    for child in state.listbox.children() {
        state.listbox.remove(&child);
    }
    let recent = state.recent.borrow();
    let show_shell_command = *state.ctrl_down.borrow();
    let results = build_results(
        &state.entry.text(),
        &state.commands,
        &state.apps,
        &recent,
        show_shell_command,
    );
    *state.items.borrow_mut() = results.clone();
    for (index, item) in results.iter().enumerate() {
        state.listbox.add(&build_result_row(item, index == 0));
    }
    state.listbox.show_all();
    if let Some(row) = state.listbox.row_at_index(0) {
        state.listbox.select_row(Some(&row));
    }
}

fn shift_selection(state: &AppState, delta: i32) {
    let row_count = state.listbox.children().len() as i32;
    if row_count == 0 { return; }
    let current = state.listbox.selected_row().map(|row| row.index()).unwrap_or(0);
    let next = (current + delta).clamp(0, row_count - 1);
    if let Some(row) = state.listbox.row_at_index(next) {
        state.listbox.select_row(Some(&row));
        state.entry.grab_focus();
    }
}

fn launch_selected(state: &AppState, explicit_index: Option<i32>) {
    let index = explicit_index.or_else(|| state.listbox.selected_row().map(|row| row.index())).unwrap_or(0);
    let Some(item) = state.items.borrow().get(index as usize).cloned() else {
        return;
    };
    let launched = match item.launch {
        LaunchTarget::None => false,
        LaunchTarget::Shell(command) => launch_shell(&command, &state.recent),
        LaunchTarget::App(app_info) => launch_app(&app_info, &state.recent),
    };
    if launched { hide_launcher(state); }
}

fn launch_shell(command: &str, recent: &RefCell<Vec<RecentEntry>>) -> bool {
    if Command::new("sh").arg("-lc").arg(command).spawn().is_ok() {
        record_recent_command(command, &mut recent.borrow_mut());
        return true;
    }
    false
}

fn launch_app(app_info: &gtk::gio::AppInfo, recent: &RefCell<Vec<RecentEntry>>) -> bool {
    if app_info.launch(&[], None::<&gtk::gio::AppLaunchContext>).is_ok() {
        record_recent_app(app_info, &mut recent.borrow_mut());
        return true;
    }
    false
}

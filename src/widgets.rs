use crate::search::LauncherItem;
use gtk::prelude::*;
use gtk::{Box as GtkBox, IconSize, Image, Label, ListBoxRow, Orientation};

pub fn build_footer_row(icon_name: &'static str, text: &str) -> GtkBox {
    let row = GtkBox::new(Orientation::Horizontal, 10);
    row.style_context().add_class("footer-row");
    row.pack_start(
        &Image::from_icon_name(Some(icon_name), IconSize::LargeToolbar),
        false,
        false,
        0,
    );

    let label = Label::new(Some(text));
    label.set_xalign(0.0);
    row.pack_start(&label, true, true, 0);
    row
}

pub fn build_result_row(item: &LauncherItem, primary: bool) -> ListBoxRow {
    let row = ListBoxRow::new();
    let card = GtkBox::new(Orientation::Horizontal, 0);
    card.style_context().add_class("result-card");
    if primary {
        card.style_context().add_class("primary");
    }

    let icon_size = if primary {
        IconSize::Dnd
    } else {
        IconSize::LargeToolbar
    };
    let icon = Image::from_icon_name(Some(item.icon_name), icon_size);
    icon.style_context().add_class("result-icon");
    card.pack_start(&icon, false, false, 0);

    let text_column = GtkBox::new(Orientation::Vertical, 0);
    text_column.set_hexpand(true);
    text_column.pack_start(&styled_label(&item.title, "result-title"), false, false, 0);
    text_column.pack_start(
        &styled_label(&item.subtitle, "result-subtitle"),
        false,
        false,
        0,
    );
    card.pack_start(&text_column, true, true, 0);

    row.add(&card);
    row
}

fn styled_label(text: &str, class_name: &'static str) -> Label {
    let label = Label::new(Some(text));
    label.set_xalign(0.0);
    label.style_context().add_class(class_name);
    label
}

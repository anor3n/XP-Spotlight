use gtk::cairo::{RectangleInt, Region};
use gtk::prelude::*;
use gtk::ApplicationWindow;

pub fn connect_rounded_corners(window: &ApplicationWindow, radius: i32) {
    window.connect_size_allocate(move |widget, allocation| {
        if allocation.width() <= 0 || allocation.height() <= 0 {
            return;
        }

        let region = rounded_region(allocation.width(), allocation.height(), radius);
        widget.shape_combine_region(Some(&region));
    });
}

fn rounded_region(width: i32, height: i32, radius: i32) -> Region {
    let radius = radius.max(0).min(width / 2).min(height / 2);
    if radius == 0 {
        return Region::create_rectangle(&RectangleInt::new(0, 0, width, height));
    }

    let region = Region::create();

    for y in 0..height {
        let inset = row_inset(height, radius, y);
        let strip_width = (width - inset * 2).max(1);
        let strip = RectangleInt::new(inset, y, strip_width, 1);
        let _ = region.union_rectangle(&strip);
    }

    region
}

fn row_inset(height: i32, radius: i32, y: i32) -> i32 {
    if y < radius {
        radius - corner_span(radius, y)
    } else if y >= height - radius {
        radius - corner_span(radius, height - y - 1)
    } else {
        0
    }
}

fn corner_span(radius: i32, y: i32) -> i32 {
    (((radius * radius - (radius - y - 1).pow(2)) as f64).sqrt().round() as i32).max(0)
}

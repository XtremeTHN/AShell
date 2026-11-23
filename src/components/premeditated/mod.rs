pub mod background;

use crate::services::{colors::ColorsService, compositor::CompositorService};

use amane::{
    Align, Color, Horizontal, Layer, LayerWindow, Palette, Rectangle, Service, Size, Vertical,
    Widget,
};

use super::label::label;

struct State {
    visible: bool,
    flick: bool,
}

impl Service for State {
    fn new() -> Self {
        Self {
            visible: false,
            flick: false,
        }
    }

    fn listen() {}
}

pub fn change_color(path: Option<&String>) {
    if let Some(wall) = path {
        Palette::write().open(wall, 16);
    }
}

pub fn flick(visible: bool) {
    println!("{}", visible);
    State::write().flick = visible;
}

pub fn toggle(args: &[String]) -> String {
    match args.first().map(|s| s.as_str()) {
        Some("change") => {
            change_color(args.get(1));
        }
        Some("flick") => {
            flick(args.get(1).map(|f| f.parse().unwrap()).unwrap());
        }
        Some("toggle") => {
            let mut s = State::write();
            s.visible = !s.visible;
        }
        Some(&_) => {}
        None => {}
    };

    String::new()
}

pub fn view() -> LayerWindow {
    let active_window_title = {
        let s = CompositorService::read();
        s.active_toplevel
            .clone()
            .map(|t| if t.title == "" { t.app_id } else { t.title })
            .unwrap_or(String::from("ArchLinux"))
    };

    let fill = Palette::read();

    let title = label(active_window_title).color(fill.on_accent());

    let Size::Fixed(width) = title.width() else {
        unreachable!()
    };

    let Size::Fixed(height) = title.height() else {
        unreachable!()
    };

    let rect = Rectangle::new()
        .width(width + 20.0)
        .height(height + 20.0)
        .child(title)
        .padding(10.0)
        .fill(fill.accent())
        .radius_bottom_left(16.0)
        .radius_bottom_right(16.0)
        .align_child(Align::Center, Align::Center);

    let container = Rectangle::new()
        .width(400.0)
        .height(60.0)
        .child(rect)
        .align_child(Align::Center, Align::Start);

    let visible = State::read().visible;

    LayerWindow::new()
        .width(400.0)
        .height(60.0)
        .anchor_horizontal(Horizontal::Middle)
        .anchor_vertical(Vertical::Top)
        .layer(Layer::Overlay)
        .visible(visible)
        .child(container)
}

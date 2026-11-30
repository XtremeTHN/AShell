use std::path::PathBuf;

use crate::services::{audio::Stream, colors::ColorsService};
use amane::{Align, Apps, DesktopApp, Image, Rectangle, Service, Text};

use crate::services::audio::AudioStreams;

struct IconInfo {
    icon: Option<String>,
    name: String,
    binary: String,
}

impl From<&Stream> for IconInfo {
    fn from(value: &Stream) -> Self {
        let s = value.clone();
        Self {
            icon: s.icon,
            name: s.name,
            binary: s.binary,
        }
    }
}

fn matches(app: &DesktopApp, s: &IconInfo) -> bool {
    let same = |a: &str, b: &str| !a.is_empty() && a.eq_ignore_ascii_case(b);

    let icon = app.icon();
    if let (Some(a), Some(b)) = (icon.as_deref(), s.icon.as_deref()) {
        if same(a, b) {
            return true;
        }
    }
    let exec = app.exec();
    let bin = exec
        .split_whitespace()
        .next()
        .unwrap_or("")
        .rsplit('/')
        .next()
        .unwrap_or("");

    if same(bin, &s.binary) {
        return true;
    }
    same(&app.name(), &s.name)
}

pub fn lookup_app_icon(icon_info: impl Into<IconInfo>, size: f32) -> Option<PathBuf> {
    let info = icon_info.into();

    let apps = Apps::read(); // in a view this subscribes, so the icon shows up once Apps finishes its scan
    for app in apps.list() {
        if matches(&app, &info) {
            return app.icon_path().map(|p| p.to_path_buf());
        }
    }

    None
}

pub fn glyph_slot(icon_name: impl Into<String>, size: f32, icon_size: Option<f32>) -> Rectangle {
    Rectangle::new()
        .width(size)
        .height(size)
        .align_child(Align::Center, Align::Center)
        .child(glyph(icon_name).size(icon_size.unwrap_or(size)))
}

pub fn glyph(icon_name: impl Into<String>) -> Text {
    let colors = ColorsService::read();
    Text::new(icon_name)
        .font("Material Symbols Rounded")
        .tight()
        .color(colors.c.on_background.value())
}

pub fn contained_icon_circular(
    icon_name: impl Into<PathBuf>,
    size: f32,
    icon_size: f32,
) -> Rectangle {
    Rectangle::new()
        .width(size)
        .height(size)
        .radius(8.0)
        .child(icon(icon_name, icon_size))
        .align_child(Align::Center, Align::Center)
        .padding(10.0)
}

pub fn icon(icon_name: impl Into<PathBuf>, size: f32) -> Rectangle {
    Rectangle::new()
        .width(size)
        .height(size)
        .fill(Image::contain(icon_name.into()))
}

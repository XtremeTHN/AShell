use std::path::PathBuf;

use crate::services::{audio::Stream, colors::ColorsService};
use amane::{Align, Apps, DesktopApp, Image, Rectangle, Service, Text};

#[derive(Default)]
pub struct IconInfo {
    icon: Option<String>,
    name: Option<String>,
    prefix: Option<String>,
    binary: Option<String>,
}

impl IconInfo {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn icon(mut self, icon_name: impl Into<String>) -> Self {
        self.icon = Some(icon_name.into());
        self
    }

    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    pub fn prefix(mut self, prefix: impl Into<String>) -> Self {
        self.prefix = Some(prefix.into());
        self
    }

    pub fn binary(mut self, binary: impl Into<String>) -> Self {
        self.binary = Some(binary.into());
        self
    }
}

impl From<&Stream> for IconInfo {
    fn from(value: &Stream) -> Self {
        let s = value.clone();
        Self {
            icon: s.icon,
            name: Some(s.name),
            prefix: None,
            binary: Some(s.binary),
        }
    }
}

fn matches(app: &DesktopApp, s: &IconInfo) -> bool {
    let same = |a: &str, b: &str| !a.is_empty() && a.eq_ignore_ascii_case(b);

    let icon = app.icon();

    if let (Some(a), Some(b)) = (icon.as_ref(), s.icon.as_deref())
        && same(a, b)
    {
        return true;
    }

    if let Some(prefix) = s.prefix.as_ref()
        && same(app.prefix(), prefix)
    {
        return true;
    }

    let exec = app.exec();
    let bin = exec
        .split_whitespace()
        .next()
        .unwrap_or("")
        .rsplit('/')
        .next()
        .unwrap_or("");

    if let Some(binary) = s.binary.as_ref()
        && same(bin, binary)
    {
        return true;
    }

    if let Some(name) = s.name.as_deref() {
        same(app.name(), name)
    } else {
        false
    }
}

pub fn lookup_desktop_entry(entry_info: impl Into<IconInfo>) -> Option<DesktopApp> {
    let info = entry_info.into();

    let apps = Apps::read();
    for app in apps.list() {
        if matches(app, &info) {
            return Some(app.clone());
        }
    }

    None
}

pub fn desktop_icon_path(desktop_app: &DesktopApp) -> Option<PathBuf> {
    desktop_app.icon_path().map(|p| p.to_path_buf())
}

pub fn lookup_app_icon(icon_info: impl Into<IconInfo>) -> Option<PathBuf> {
    desktop_icon_path(&lookup_desktop_entry(icon_info)?)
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

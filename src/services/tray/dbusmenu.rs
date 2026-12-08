//! com.canonical.dbusmenu client: reads an app's tray menu and sends clicks back.

use std::{
    path::PathBuf,
    time::{SystemTime, UNIX_EPOCH},
};

use amane::{Argument, Bus, Value};

use crate::{components::icon::pixmap_to_bitmap_path, services::tray::image_pixmap};

pub const INTERFACE: &str = "com.canonical.dbusmenu";
const MAX_DEPTH: usize = 8; // the data comes from other processes

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Toggle {
    #[default]
    None,
    Check(bool),
    Radio(bool),
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct MenuItem {
    /// Pass this to `menu_click`. The root is 0 and has no label of its own.
    pub id: i32,
    pub label: String,
    pub enabled: bool,
    pub separator: bool,
    /// A freedesktop icon name, often empty.
    pub icon_name: String,
    pub icon_path: Option<PathBuf>,
    pub toggle: Toggle,
    pub submenu: Vec<MenuItem>,
}

/// A property that's missing means "use the default", which isn't `false` for `enabled` and `visible`.
fn flag(props: &Value, key: &str, default: bool) -> bool {
    let value = props.get(key);
    if matches!(value, Value::Nothing) {
        default
    } else {
        value.bool()
    }
}

/// "_File" -> "File" (a single underscore marks the mnemonic), "__" -> "_".
fn clean_label(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut chars = raw.chars().peekable();
    while let Some(c) = chars.next() {
        if c != '_' {
            out.push(c);
        } else if chars.peek() == Some(&'_') {
            out.push('_');
            chars.next();
        }
    }
    out
}

/// One layout node is `(id, properties, children)`. Hidden items are dropped here.
fn parse(node: &Value, depth: usize) -> Option<MenuItem> {
    let [id, props, children] = node.list() else {
        return None;
    };

    if !flag(props, "visible", true) {
        return None;
    }

    let kind = props.get("type").text().to_string();
    let on = props.get("toggle-state").number() as i32 == 1;
    let toggle = match props.get("toggle-type").text().to_string().as_str() {
        "checkmark" => Toggle::Check(on),
        "radio" => Toggle::Radio(on),
        _ => Toggle::None,
    };

    let label = props.get("label").text().to_string();

    let submenu = if depth < MAX_DEPTH {
        children
            .list()
            .iter()
            .filter_map(|child| parse(child, depth + 1))
            .collect()
    } else {
        Vec::new()
    };

    let icon_name = props.get("icon-name").text().to_string();
    let icon_data = image_pixmap(props.get("icon-data"));
    let icon_path = pixmap_to_bitmap_path(icon_data, 16);

    Some(MenuItem {
        id: id.number() as i32,
        label: clean_label(&label),
        enabled: flag(props, "enabled", true),
        separator: kind == "separator",
        icon_name,
        icon_path,
        toggle,
        submenu,
    })
}

/// Reads the whole menu. Blocks on D-Bus, so call it from a thread.
pub fn fetch(destination: &str, path: &str) -> Option<MenuItem> {
    let response = Bus::session().call(
        destination,
        path,
        INTERFACE,
        "GetLayout",
        // parent 0 (the root), unlimited depth, every property
        &[
            Argument::from(0i32),
            Argument::from(-1i32),
            Argument::TextList(Vec::new()),
        ],
    );

    // the answer is (revision, layout)
    let [_revision, layout] = response.list() else {
        log::warn!("GetLayout failed on {destination}{path}");
        return None;
    };
    parse(layout, 0)
}

/// Apps that build submenus lazily fill them in when asked.
pub fn about_to_show(destination: &str, path: &str, id: i32) {
    Bus::session().call(
        destination,
        path,
        INTERFACE,
        "AboutToShow",
        &[Argument::from(id)],
    );
}

pub fn send_event(destination: &str, path: &str, id: i32, event: &str) {
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as u32)
        .unwrap_or(0);

    Bus::session().call(
        destination,
        path,
        INTERFACE,
        "Event",
        &[
            Argument::from(id),
            Argument::from(event),
            Argument::Variant(Box::new(Argument::from(0i32))),
            Argument::from(timestamp),
        ],
    );
}

use crate::components::icon::{IconInfo, lookup_desktop_entry};

pub mod usb;
pub mod wallpaper;

pub fn get_app_name(app_id: impl Into<String>) -> String {
    let id = app_id.into();
    let entry = lookup_desktop_entry(IconInfo::new().prefix(id.clone()));
    entry.map(|e| e.name().to_string()).unwrap_or(id)
}

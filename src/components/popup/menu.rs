use std::{path::PathBuf, sync::Arc};

use amane::register;

use crate::{components::icon::pixmap_to_bitmap_path, services::tray::ImagePixMap};

pub type PopupMenuItemCallback = Arc<dyn Fn() + Send + Sync + 'static>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ItemRole {
    Button,
    Separator,
}

pub struct PopupMenuItem {
    pub owner: String,
    pub icon_name: Option<String>,
    pub icon_path: Option<PathBuf>,
    pub label: Option<String>,
    pub callback: Option<PopupMenuItemCallback>,
    pub role: ItemRole,
}

impl PopupMenuItem {
    pub fn new(owner: impl Into<String>) -> Self {
        Self {
            owner: owner.into(),
            label: None,
            icon_name: None,
            callback: None,
            role: ItemRole::Button,
            icon_path: None,
        }
    }

    pub fn new_separator() -> Self {
        Self {
            owner: String::from("separator"),
            icon_name: None,
            label: None,
            role: ItemRole::Separator,
            callback: None,
            icon_path: None,
        }
    }

    pub fn callback<F>(mut self, callback: F) -> Self
    where
        F: Fn() + Send + Sync + 'static,
    {
        self.callback = Some(Arc::new(callback) as PopupMenuItemCallback);
        self
    }

    pub fn icon_name(mut self, icon_name: impl Into<String>) -> Self {
        self.icon_name = Some(icon_name.into());
        self
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn icon_path(mut self, path: PathBuf) -> Self {
        self.icon_path = Some(path);
        self
    }
}

pub mod dbusmenu;

use std::{
    collections::BTreeMap,
    path::PathBuf,
    sync::{
        Arc, RwLock,
        atomic::{AtomicBool, AtomicU8, Ordering},
    },
    thread,
};

use amane::{Argument, Bus, Method, Service, Value};

use crate::components::icon::pixmap_to_bitmap_path;

pub type PixMap = (i32, i32, Vec<u8>);
pub type ImagePixMap = Vec<PixMap>;

const WATCHER_PATH: &str = "/StatusNotifierWatcher";
const ITEM_PATH: &str = "/StatusNotifierItem";
const PROPS_INTERFACE: &str = "org.freedesktop.DBus.Properties";
const INTERFACE: &str = "org.kde.StatusNotifierWatcher";
const ITEM_INTERFACE: &str = "org.kde.StatusNotifierItem";

const WATCHER_PROPERTIES: [&str; 3] = [
    "RegisteredStatusNotifierItems",
    "IsStatusNotifierHostRegistered",
    "ProtocolVersion",
];

// what a signal asks to be read again
const ICONS: u8 = 1 << 0; // icons, overlay, attention, theme path
const TITLE: u8 = 1 << 1;
const STATUS: u8 = 1 << 2;
const TOOLTIP: u8 = 1 << 3;
const META: u8 = 1 << 4; // category, id, menu, window id...
const MENU: u8 = 1 << 5;
const ALL: u8 = ICONS | TITLE | STATUS | TOOLTIP | META | MENU;

pub fn invalid_arguments(method: &Method) {
    method.reply_error(
        "org.freedesktop.DBus.Error.InvalidArgs",
        "Invalid arguments".to_string(),
    );
}

pub fn invalid_method(method: &Method, name: &str) {
    method.reply_error(
        "org.freedesktop.DBus.Error.UnknownMethod",
        format!("Unknown method: {}", name),
    );
}

pub fn invalid_interface(method: &Method, interface: &str) {
    method.reply_error(
        "org.freedesktop.DBus.Error.UnknownInterface",
        format!("Unknown interface: {}", interface),
    );
}

pub fn invalid_property(method: &Method, property: &str) {
    method.reply_error(
        "org.freedesktop.DBus.Error.UnknownProperty",
        format!("Unknown property: {}", property),
    );
}

// data comes from other processes: skip bad entries, never panic
fn image_pixmap(value: &Value) -> Arc<ImagePixMap> {
    value
        .list()
        .iter()
        .filter_map(|v| {
            let [width, height, data] = v.list() else {
                log::warn!("malformed pixmap entry");
                return None;
            };

            let (w, h) = (width.number() as i32, height.number() as i32);
            if w <= 0 || h <= 0 {
                return None;
            }

            let bytes = data.bytes();

            // ARGB32 is exactly 4 bytes per pixel
            let expected = (w as usize).checked_mul(h as usize)?.checked_mul(4)?;
            if bytes.len() != expected {
                log::warn!("bad pixmap: {w}x{h} with {} bytes", bytes.len());
                return None;
            }

            Some((w, h, bytes.to_vec()))
        })
        .collect::<ImagePixMap>()
        .into()
}

fn text(v: &Value, key: &str) -> String {
    v.get(key).text().to_string()
}

#[derive(Default, Debug)]
pub struct ToolTip {
    pub icon_name: String,
    pub icon_data: Arc<ImagePixMap>,
    pub title: String,
    pub description: String,
}

impl From<&Value> for ToolTip {
    fn from(value: &Value) -> Self {
        let [icon_name, icon_data, title, description] = value.list() else {
            return Self::default();
        };

        Self {
            icon_name: icon_name.text().to_string(),
            icon_data: image_pixmap(icon_data),
            title: title.text().to_string(),
            description: description.text().to_string(),
        }
    }
}

#[derive(Default, Debug)]
pub struct StatusNotifierItemState {
    pub category: String,
    pub id: String,
    pub title: String,
    pub status: String,
    pub window_id: u64,
    pub icon_theme_path: String,
    pub menu: String,
    pub item_is_menu: bool,
    pub icon_name: String,
    pub icon_pixmap: Arc<ImagePixMap>,
    pub overlay_icon_name: String,
    pub overlay_icon_pixmap: Arc<ImagePixMap>,
    pub attention_icon_name: String,
    pub attention_icon_pixmap: Arc<ImagePixMap>,
    pub attention_movie_name: String,
    pub tooltip: ToolTip,

    pub icon_path: Option<PathBuf>, // what register() returned
    pub menu_layout: Option<Arc<dbusmenu::MenuItem>>,
}

impl StatusNotifierItemState {
    // only the groups in `flags` are touched
    fn update(&mut self, props: &Value, flags: u8) {
        if flags & META != 0 {
            self.category = text(props, "Category");
            self.id = text(props, "Id");
            self.window_id = props.get("WindowId").number() as u64;
            self.menu = text(props, "Menu");
            self.item_is_menu = props.get("ItemIsMenu").bool();
            self.attention_movie_name = text(props, "AttentionMovieName");
        }
        if flags & ICONS != 0 {
            self.icon_theme_path = text(props, "IconThemePath");
            self.icon_name = text(props, "IconName");
            self.icon_pixmap = image_pixmap(props.get("IconPixmap"));
            let new_path = pixmap_to_bitmap_path(self.icon_pixmap.clone(), 24);
            if self.icon_path != new_path {
                if let Some(old) = self.icon_path.take() {
                    amane::unregister(&old);
                }
                self.icon_path = new_path;
            }

            self.overlay_icon_name = text(props, "OverlayIconName");
            self.overlay_icon_pixmap = image_pixmap(props.get("OverlayIconPixmap"));
            self.attention_icon_name = text(props, "AttentionIconName");
            self.attention_icon_pixmap = image_pixmap(props.get("AttentionIconPixmap"));
        }
        if flags & TITLE != 0 {
            self.title = text(props, "Title");
        }
        if flags & STATUS != 0 {
            self.status = text(props, "Status");
        }
        if flags & TOOLTIP != 0 {
            self.tooltip = ToolTip::from(props.get("ToolTip"));
        }
    }
}

#[derive(Clone)]
pub struct StatusNotifierItem {
    // what the watcher reports: destination + path, e.g. ":1.407/StatusNotifierItem"
    address: String,
    // where calls go: a unique or well-known name
    destination: String,
    // the unique name signals arrive from
    unique: String,
    path: String,

    state: Arc<RwLock<StatusNotifierItemState>>,

    // refresh requests waiting for the worker, and whether a worker is running
    dirty: Arc<AtomicU8>,
    busy: Arc<AtomicBool>,
}

impl StatusNotifierItem {
    fn new(address: String, destination: String, unique: String, path: String) -> Self {
        Self {
            address,
            destination,
            unique,
            path,
            state: Arc::default(),
            dirty: Arc::default(),
            busy: Arc::default(),
        }
    }

    pub fn props(&self) -> Arc<RwLock<StatusNotifierItemState>> {
        self.state.clone()
    }

    // never blocks: bursts of signals merge into one GetAll on a short-lived
    // worker, and a hung app only stalls its own item
    fn request(&self, flags: u8) {
        self.dirty.fetch_or(flags, Ordering::SeqCst);

        // a worker is already running and will pick these flags up
        if self.busy.swap(true, Ordering::SeqCst) {
            return;
        }

        let item = self.clone();
        thread::spawn(move || {
            loop {
                let flags = item.dirty.swap(0, Ordering::SeqCst);
                if flags != 0 {
                    item.refresh(flags);
                    continue;
                }

                item.busy.store(false, Ordering::SeqCst);

                // a request may have landed between the swap and the store
                if item.dirty.load(Ordering::SeqCst) == 0 || item.busy.swap(true, Ordering::SeqCst)
                {
                    return;
                }
            }
        });
    }

    fn refresh(&self, flags: u8) {
        let property_flags = flags & !MENU;
        if property_flags != 0 {
            let response = Bus::session().call(
                &self.destination,
                &self.path,
                PROPS_INTERFACE,
                "GetAll",
                &[Argument::from(ITEM_INTERFACE)],
            );

            if !matches!(response, Value::Map(_)) {
                log::warn!("GetAll failed on {}", self.address);
                return;
            }

            self.state
                .write()
                .unwrap_or_else(|e| e.into_inner())
                .update(&response, property_flags);
        }

        // after GetAll, so a new menu path is already known
        if flags & MENU != 0 {
            self.refresh_menu();
        }
    }

    fn menu_path(&self) -> String {
        self.state
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .menu
            .clone()
    }

    fn refresh_menu(&self) {
        let path = self.menu_path();

        // "/NO_DBUSMENU" is libappindicator's way of saying "no menu"
        let layout = if path.is_empty() || path == "/NO_DBUSMENU" {
            None
        } else {
            dbusmenu::fetch(&self.destination, &path).map(Arc::new)
        };

        self.state
            .write()
            .unwrap_or_else(|e| e.into_inner())
            .menu_layout = layout;
    }

    /// Asks the app to refresh its menu, reads it, then calls `then` with the result.
    /// It runs on a worker thread, so it's safe to call from a click handler.
    pub fn open_menu(&self, then: impl FnOnce(Arc<dbusmenu::MenuItem>) + Send + 'static) {
        let item = self.clone();
        thread::spawn(move || {
            let path = item.menu_path();
            if path.is_empty() || path == "/NO_DBUSMENU" {
                return;
            }
            dbusmenu::about_to_show(&item.destination, &path, 0);
            item.refresh_menu();

            let layout = item
                .state
                .read()
                .unwrap_or_else(|e| e.into_inner())
                .menu_layout
                .clone();
            if let Some(layout) = layout {
                then(layout);
            }
        });
    }

    pub fn menu_click(&self, id: i32) {
        let destination = self.destination.clone();
        let path = self.menu_path();
        thread::spawn(move || dbusmenu::send_event(&destination, &path, id, "clicked"));
    }
}

#[derive(Default)]
pub struct StatusNotifierWatcherProperties {
    pub registered_status_notifier_items: Vec<StatusNotifierItem>,
    pub registered_status_notifier_hosts: Vec<String>,
}

fn watcher_property(name: &str) -> Option<Argument> {
    let state = StatusNotifierWatcherProperties::read();

    match name {
        "RegisteredStatusNotifierItems" => Some(Argument::TextList(
            state
                .registered_status_notifier_items
                .iter()
                .map(|i| i.address.clone())
                .collect(),
        )),
        "IsStatusNotifierHostRegistered" => Some(Argument::Bool(
            // !state.registered_status_notifier_hosts.is_empty(),
            true,
        )),
        "ProtocolVersion" => Some(Argument::Int(0)),
        _ => None,
    }
}

fn variant(arg: Argument) -> Argument {
    Argument::Variant(Box::new(arg))
}

fn first_text(method: &Method) -> Option<String> {
    method
        .arguments()
        .first()
        .map(|a| a.text().to_string())
        .filter(|s| !s.is_empty())
}

// the registration string comes in three shapes:
//   "/some/path"        libappindicator, the item is whoever sent it
//   "name/some/path"    name plus path
//   "name"              path defaults to /StatusNotifierItem
fn split_service(service: &str, sender: &str) -> Option<(String, String)> {
    if service.is_empty() {
        return None;
    }

    if service.starts_with('/') {
        return (!sender.is_empty()).then(|| (sender.to_string(), service.to_string()));
    }

    match service.split_once('/') {
        Some((destination, path)) if !destination.is_empty() => {
            Some((destination.to_string(), format!("/{path}")))
        }
        Some(_) => None,
        None => Some((service.to_string(), ITEM_PATH.to_string())),
    }
}

fn find_item(sender: &str, path: &str) -> Option<StatusNotifierItem> {
    StatusNotifierWatcherProperties::read()
        .registered_status_notifier_items
        .iter()
        .find(|i| i.unique == sender && i.path == path)
        .cloned()
}

pub struct StatusNotifierWatcher;

fn find_item_by_menu(sender: &str, path: &str) -> Option<StatusNotifierItem> {
    StatusNotifierWatcherProperties::read()
        .registered_status_notifier_items
        .iter()
        .find(|i| {
            i.unique == sender && i.state.read().unwrap_or_else(|e| e.into_inner()).menu == path
        })
        .cloned()
}

impl StatusNotifierWatcher {
    fn spawn_menu_dispatch() {
        thread::spawn(|| {
            for signal in Bus::session().batch_signals(dbusmenu::INTERFACE) {
                if !matches!(signal.name(), "LayoutUpdated" | "ItemsPropertiesUpdated") {
                    continue;
                }
                if let Some(item) = find_item_by_menu(signal.sender(), signal.path()) {
                    item.request(MENU); // bursts merge, like the other flags
                }
            }
        });
    }

    fn spawn_signal_dispatch() {
        thread::spawn(|| {
            for signal in Bus::session().batch_signals(ITEM_INTERFACE) {
                let Some(item) = find_item(signal.sender(), signal.path()) else {
                    log::debug!("signal from unregistered item: {}", signal.sender());
                    continue;
                };

                let flags = match signal.name() {
                    "NewIcon" | "NewOverlayIcon" | "NewAttentionIcon" | "NewIconThemePath" => ICONS,
                    "NewTitle" => TITLE,
                    "NewStatus" => STATUS,
                    "NewToolTip" => TOOLTIP,
                    "NewMenu" => META | MENU,
                    _ => continue,
                };

                item.request(flags);
            }
        });
    }

    fn emit_properties_changed() {
        let mut changed = BTreeMap::new();
        for name in WATCHER_PROPERTIES {
            if let Some(value) = watcher_property(name) {
                changed.insert(name.to_string(), value);
            }
        }

        Bus::session().emit(
            WATCHER_PATH,
            PROPS_INTERFACE,
            "PropertiesChanged",
            &[
                Argument::from(INTERFACE),
                Argument::Map(changed),
                Argument::TextList(Vec::new()),
            ],
        );
    }

    // returns false when the registration is unusable; fast, so the reply
    // goes out before the first (slow) GetAll
    fn register_status_notifier_item(service: &str, sender: &str) -> bool {
        let Some((destination, path)) = split_service(service, sender) else {
            log::warn!("bad item registration: {service:?}");
            return false;
        };

        let bus = Bus::session();

        let Some(unique) = bus.name_owner(&destination) else {
            log::warn!("{destination} is not on the bus");
            return false;
        };

        let address = format!("{destination}{path}");
        let item = StatusNotifierItem::new(address.clone(), destination.clone(), unique, path);

        {
            let mut state = StatusNotifierWatcherProperties::write();
            if state
                .registered_status_notifier_items
                .iter()
                .any(|i| i.address == address)
            {
                return true;
            }
            state.registered_status_notifier_items.push(item.clone());
        }

        bus.emit(
            WATCHER_PATH,
            INTERFACE,
            "StatusNotifierItemRegistered",
            &[Argument::Text(address.clone())],
        );
        Self::emit_properties_changed();

        let gone = address.clone();
        bus.watch_name(destination.clone(), move || {
            StatusNotifierWatcher::unregister_item(&gone);
        });

        // the app may have died before the watch existed
        if bus.name_owner(&destination).is_none() {
            Self::unregister_item(&address);
            return true;
        }

        item.request(ALL);
        true
    }

    fn unregister_item(address: &str) {
        let removed = {
            let mut state = StatusNotifierWatcherProperties::write();
            let items = &mut state.registered_status_notifier_items;

            match items.iter().position(|i| i.address == address) {
                Some(pos) => {
                    let item = items.remove(pos);
                    let props = item.props();
                    let props = props.read().unwrap_or_else(|e| e.into_inner());
                    if let Some(path) = &props.icon_path {
                        amane::unregister(path);
                    }
                    true
                }
                None => false,
            }
        };

        if removed {
            Bus::session().emit(
                WATCHER_PATH,
                INTERFACE,
                "StatusNotifierItemUnregistered",
                &[Argument::Text(address.to_string())],
            );
            Self::emit_properties_changed();
        }
    }

    fn register_status_notifier_host(service: &str) -> bool {
        let bus = Bus::session();

        // a host owns its name before it registers
        if bus.name_owner(service).is_none() {
            log::warn!("host name {service} has no owner");
            return false;
        }

        {
            let mut state = StatusNotifierWatcherProperties::write();
            if state
                .registered_status_notifier_hosts
                .iter()
                .any(|h| h == service)
            {
                return true;
            }
            state
                .registered_status_notifier_hosts
                .push(service.to_string());
        }

        // this signal has no arguments
        bus.emit(WATCHER_PATH, INTERFACE, "StatusNotifierHostRegistered", &[]);
        Self::emit_properties_changed();

        let gone = service.to_string();
        bus.watch_name(service.to_string(), move || {
            StatusNotifierWatcher::unregister_host(&gone);
        });

        true
    }

    fn unregister_host(service: &str) {
        let removed = {
            let mut state = StatusNotifierWatcherProperties::write();
            let before = state.registered_status_notifier_hosts.len();
            state
                .registered_status_notifier_hosts
                .retain(|h| h != service);
            before != state.registered_status_notifier_hosts.len()
        };

        if removed {
            Bus::session().emit(
                WATCHER_PATH,
                INTERFACE,
                "StatusNotifierHostUnregistered",
                &[],
            );
            Self::emit_properties_changed();
        }
    }
}

impl Service for StatusNotifierWatcherProperties {
    fn new() -> Self {
        Self::default()
    }

    fn listen() {
        let bus = Bus::session();
        let methods = bus.methods(WATCHER_PATH, PROPS_INTERFACE);

        if !bus.own("org.kde.StatusNotifierWatcher") {
            log::warn!("There is another status notifier watcher running");
            return;
        }

        for method in methods {
            match method.name() {
                "Get" => {
                    let [interface, property] = method.arguments() else {
                        invalid_arguments(&method);
                        continue;
                    };

                    if interface.text() != INTERFACE {
                        invalid_interface(&method, interface.text());
                        continue;
                    }

                    match watcher_property(property.text()) {
                        Some(value) => method.reply(&[variant(value)]),
                        None => invalid_property(&method, property.text()),
                    }
                }
                "GetAll" => {
                    let [interface] = method.arguments() else {
                        invalid_arguments(&method);
                        continue;
                    };

                    if interface.text() != INTERFACE {
                        invalid_interface(&method, interface.text());
                        continue;
                    }

                    let props: BTreeMap<String, Argument> = WATCHER_PROPERTIES
                        .iter()
                        .filter_map(|n| watcher_property(n).map(|v| (n.to_string(), v)))
                        .collect();

                    method.reply(&[Argument::Map(props)]);
                }
                other => {
                    log::warn!("unknown method: {other}");
                    invalid_method(&method, other);
                }
            }
        }
    }
}

impl Service for StatusNotifierWatcher {
    fn new() -> Self {
        Self
    }

    fn listen() {
        let bus = Bus::session();
        bus.watch();
        Self::spawn_signal_dispatch();
        Self::spawn_menu_dispatch();

        let methods = bus.methods(WATCHER_PATH, INTERFACE);

        for method in methods {
            match method.name() {
                "RegisterStatusNotifierItem" => {
                    let Some(service) = first_text(&method) else {
                        invalid_arguments(&method);
                        continue;
                    };

                    if Self::register_status_notifier_item(&service, method.sender()) {
                        method.reply(&[]);
                    } else {
                        method.reply_error(
                            "org.freedesktop.DBus.Error.InvalidArgs",
                            format!("cannot register item: {service}"),
                        );
                    }
                }
                "RegisterStatusNotifierHost" => {
                    let Some(service) = first_text(&method) else {
                        invalid_arguments(&method);
                        continue;
                    };

                    if Self::register_status_notifier_host(&service) {
                        method.reply(&[]);
                    } else {
                        method.reply_error(
                            "org.freedesktop.DBus.Error.InvalidArgs",
                            format!("cannot register host: {service}"),
                        );
                    }
                }
                other => {
                    log::debug!("Unknown method: {other}");
                    invalid_method(&method, other);
                }
            }
        }
    }
}

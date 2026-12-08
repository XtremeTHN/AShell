use crate::components::button::to_button;
use crate::components::icon::{IconInfo, icon, lookup_app_icon, lookup_icon, lookup_icon_in};
use crate::components::popup::{menu::PopupMenuItem, state::PopupState};
use crate::components::statusicons::temps::temperatures;
use crate::components::{Widgets, fixed_width};
use crate::services::tray::{
    StatusNotifierItem, StatusNotifierWatcherProperties,
    dbusmenu::{MenuItem, Toggle},
};
use crate::services::{clock::Clock, colors::ColorsService};

use super::label::label;
use super::mrow::{ROW_PADDING, row};
use super::statusicons::all::all_status;
use amane::Align::{self, End};
use amane::{Button, Monitor};
use amane::{
    Full, Justify, Layer, LayerWindow, Padding, Rectangle, Row, Service, Size::Parent, Vertical,
    children,
};

mod active_window;
pub mod bar_container;
mod workspaces;

use bar_container::bar_container;

const TRAY_MENU: &str = "tray-menu";
const POPUP_Y: f32 = 30.0;

fn popup_items(item: &StatusNotifierItem, menu: &MenuItem) -> Vec<PopupMenuItem> {
    menu.submenu
        .iter()
        .map(|m| {
            if m.separator {
                return PopupMenuItem::new_separator();
            }

            let mark = match m.toggle {
                Toggle::Check(true) | Toggle::Radio(true) => "✓ ",
                _ => "",
            };

            let item = item.clone();
            let id = m.id;
            let mut i = PopupMenuItem::new(TRAY_MENU)
                .label(format!("{mark}{}", m.label))
                .callback(move || item.menu_click(id));

            if !m.icon_name.is_empty()
                && let Some(icon_path) = lookup_icon(&m.icon_name)
            {
                i = i.icon_path(icon_path)
            }

            if let Some(icon_data_path) = m.icon_path.clone() {
                i = i.icon_path(icon_data_path)
            }

            i
        })
        .collect()
}

fn left() -> Row {
    row(
        vec![workspaces::workspaces(), active_window::active_window()],
        ROW_PADDING,
    )
}

fn date() -> Rectangle {
    let clock = Clock::read();

    bar_container(label(clock.date.as_str()), 30.0).align_child(End, End)
}

fn clock() -> Rectangle {
    let clock = Clock::read();
    let lbl = label(clock.time.as_str());
    let status = all_status();

    let row = Row::new(children!(lbl, status));
    bar_container(row, 30.0)
}

const TRAY_ICON: f32 = 16.0;
const TRAY_GAP: f32 = 10.0;

fn tray(right_edge: f32) -> Rectangle {
    let notifier = StatusNotifierWatcherProperties::read();

    let mut icons: Vec<(StatusNotifierItem, Rectangle)> = Vec::new();
    for x in notifier.registered_status_notifier_items.iter() {
        let _props = x.props();
        let props = _props.read().expect("er");
        let rect;

        if let Some(icon_path) = lookup_app_icon(IconInfo::new().icon(&props.icon_name)) {
            rect = icon(icon_path, 16.0);
        } else if !props.icon_theme_path.is_empty()
            && let Some(path) = lookup_icon_in(&props.icon_name, &props.icon_theme_path)
        {
            rect = icon(path, 16.0)
        } else if !props.icon_pixmap.is_empty()
            && let Some(path) = props.icon_path.as_ref()
        {
            rect = icon(path, 16.0);
        } else {
            log::warn!("Couldn't identify icon: {:#?}", props);
            continue;
        }

        icons.push((x.clone(), rect));
    }

    let count = icons.len();
    let mut children = Widgets::new();
    for (slot, (item, rect)) in icons.into_iter().enumerate() {
        // distance from the right edge of the icon row to this icon's left edge
        let from_right = (count - slot) as f32 * TRAY_ICON + (count - slot - 1) as f32 * TRAY_GAP;
        let x = right_edge - from_right;

        children.push(Box::new(rect.on_release(move |b| match b {
            Button::Left => {
                let i = item.clone();
                item.open_menu(move |menu| {
                    PopupState::toggle(
                        format!("{}-{}", TRAY_MENU, i.props().clone().read().unwrap().id),
                        popup_items(&i, &menu),
                        x,
                        POPUP_Y,
                    );
                });
            }
            Button::Right => {}
            _ => {}
        })));
    }

    let row = Row::new(children).gap(10.0);
    bar_container(row, 30.0)
}

fn right() -> Row {
    let mut children = vec![temperatures()];

    let btt = to_button("clock", clock(), None);
    let date = date();

    let tray_items = &StatusNotifierWatcherProperties::read().registered_status_notifier_items;
    if !tray_items.is_empty() {
        let position = 1920.0 - (fixed_width(&btt) + fixed_width(&date) + 4.0 + 10.0) - 68.0;
        children.push(tray(position));
    }

    children.push(date);
    children.push(btt);
    row(children, ROW_PADDING)
}

fn content() -> Rectangle {
    let background = ColorsService::read().c.background.value();

    Rectangle::new()
        .width(Parent)
        .height(Parent)
        .fill(background)
        .padding(Padding {
            left: 10.0,
            right: 10.0,
            top: 10.0,
            bottom: 10.0,
        })
        .align_child(Align::Center, Align::Center)
        .child(
            Row::new(children!(left(), right()))
                .width(Parent)
                .justify(Justify::SpaceBetween),
        )
}

pub fn view(_mon: &Monitor) -> LayerWindow {
    crate::services::log::log_frame("bar");
    LayerWindow::new()
        .width(Full)
        .height(45.0)
        .anchor_vertical(Vertical::Top)
        .layer(Layer::Top)
        .space(amane::Zone::Reserve)
        .child(content())
}

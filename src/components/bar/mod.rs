use crate::components::Widgets;
use crate::components::button::to_button;
use crate::components::icon::{IconInfo, icon, lookup_app_icon, lookup_icon};
use crate::components::popup::{menu::PopupMenuItem, state::PopupState};
use crate::components::statusicons::temps::temperatures;
use crate::services::tray::StatusNotifierWatcherProperties;
use crate::services::{clock::Clock, colors::ColorsService};

use super::label::label;
use super::mrow::{ROW_PADDING, row};
use super::statusicons::all::all_status;
use amane::Align::{self, End};
use amane::Monitor;
use amane::{
    Full, Justify, Layer, LayerWindow, Padding, Rectangle, Row, Service, Size::Parent, Vertical,
    children,
};

mod active_window;
pub mod bar_container;
mod workspaces;

use bar_container::bar_container;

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

fn tray() -> Rectangle {
    let mut children = Widgets::new();
    let notifier = StatusNotifierWatcherProperties::read();

    for x in notifier.registered_status_notifier_items.iter() {
        let _props = x.props();
        let props = _props.read().expect("er");

        if let Some(icon_path) = lookup_app_icon(IconInfo::new().icon(&props.icon_name)) {
            children.push(Box::new(icon(icon_path, 16.0)));
        } else if !props.icon_theme_path.is_empty()
            && let Some(path) = lookup_icon(&props.icon_name, &props.icon_theme_path)
        {
            children.push(Box::new(icon(path, 16.0)))
        } else if !props.icon_pixmap.is_empty()
            && let Some(path) = props.icon_path.as_ref()
        {
            children.push(Box::new(icon(path, 16.0)));
        } else {
            log::warn!("Couldn't identify icon: {:#?}", props);
            continue;
        }
    }

    let row = Row::new(children).gap(10.0);
    bar_container(row, 30.0)
}

fn right() -> Row {
    let btt = to_button("clock", clock(), None);
    row(vec![temperatures(), tray(), date(), btt], ROW_PADDING)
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

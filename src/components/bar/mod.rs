use crate::components::button::to_button;
use crate::components::popup::{menu::PopupMenuItem, state::PopupState};
use crate::components::statusicons::temps::temperatures;
use crate::services::{clock::Clock, colors::ColorsService};

use super::label::label;
use super::mrow::{ROW_PADDING, row};
use super::statusicons::all::all_status;
use amane::Align::{self, End};
use amane::{
    Full, Justify, Layer, LayerWindow, Padding, Rectangle, Row, Service, Size::Parent, Vertical,
    children,
};

mod active_window;
pub mod bar_container;
mod workspaces;

use bar_container::bar_container;

struct State {
    visible: bool,
}

impl Service for State {
    fn new() -> Self {
        Self { visible: true }
    }

    fn listen() {}
}

pub fn toggle(_: &[String]) -> String {
    let mut s = State::write();
    s.visible = !s.visible;

    String::new()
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

fn right() -> Row {
    let btt = to_button("clock", clock(), None);
    row(
        vec![
            temperatures().on_click(|_| {
                PopupState::toggle(
                    "quick",
                    vec![PopupMenuItem::new("quick").icon_name("home").label("Home")],
                    1000.0,
                    600.0,
                );
            }),
            date(),
            btt,
        ],
        ROW_PADDING,
    )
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

pub fn view() -> LayerWindow {
    let visible = State::read().visible;

    let mut w = LayerWindow::new()
        .width(Full)
        .height(45.0)
        .anchor_vertical(Vertical::Top)
        .layer(Layer::Top)
        .visible(visible)
        .child(content());

    w
}

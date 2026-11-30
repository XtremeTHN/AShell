pub mod brightness_slider;
pub mod power;
pub mod quickaudio;
pub mod quickbluetooth;
pub mod quickbutton;
pub mod quickmenu;
pub mod quicknetwork;
pub mod state;

use crate::{
    components::{button::circular_button, icon::glyph},
    services::{backlight::Backlight, colors::ColorsService},
};
use amane::{
    Align::{Center, End, Start},
    Column, InputArea, Justify, LayerWindow, Margin, Rectangle, Row, Service, Widget, children,
};

pub const TOP_MAX_HEIGHT: f32 = 30.0;

pub const QUICKSETTINGS_MAX_PANEL_WIDTH: f32 = 360.0;
pub const QUICKSETTINGS_MAX_PANEL_HEIGHT: f32 = 1080.0;
pub const QUICKSETTINGS_MAX_CONTENT_WIDTH: f32 = QUICKSETTINGS_MAX_PANEL_WIDTH - 30.0;
pub const QUICKSETTINGS_MAX_CONTENT_HEIGHT: f32 = 350.0;

pub const QUICKSETTINGS_BUTTON_WIDTH: f32 = QUICKSETTINGS_MAX_CONTENT_WIDTH / 2.0 - 5.0;
pub const QUICKSETTINGS_BUTTON_HEIGHT: f32 = 60.0;

fn settings_btt() -> Rectangle {
    circular_button(
        "quicksettings-settings-btt",
        glyph("settings").size(16.0),
        TOP_MAX_HEIGHT,
        None,
        Some(|| {}), // TODO: implement settings
    )
    .padding(10.0)
}

fn top() -> Row {
    Row::new(children!(settings_btt(), power::power_group()))
        .gap(5.0)
        .width(QUICKSETTINGS_MAX_CONTENT_WIDTH)
        .justify(Justify::SpaceBetween)
}

fn middle() -> Column {
    let first_row = Row::new(children!(
        quicknetwork::quicknetwork(),
        quickbluetooth::quickbluetooth()
    ))
    .width(QUICKSETTINGS_MAX_CONTENT_WIDTH)
    .justify(Justify::SpaceBetween);

    let mut column_children = children!(first_row);

    if Backlight::read().available {
        column_children.push(Box::new(brightness_slider::brightness_slider(
            QUICKSETTINGS_MAX_CONTENT_WIDTH,
            32.0,
        )));
    }

    column_children.push(Box::new(quickaudio::audio_slider(
        QUICKSETTINGS_MAX_CONTENT_WIDTH - 40.0,
        32.0,
    )));

    Column::new(column_children).gap(10.0)
}

fn content() -> Rectangle {
    let background = ColorsService::read().c.background.value();

    let frame = state::State::read().navigator.frame();
    let (child, h) = frame.render(
        || {
            Box::new(
                Column::new(children!(top(), middle()))
                    .align(Start)
                    .gap(10.0),
            )
        },
        QUICKSETTINGS_MAX_CONTENT_WIDTH,
    );

    Rectangle::new()
        .width(QUICKSETTINGS_MAX_PANEL_WIDTH)
        .height(h + 35.0)
        .fill(background)
        .align_child(Center, End)
        .radius(18.0)
        .padding(20.0)
        .boxed_child(child)
}

pub fn toggle(_: &[String]) -> String {
    let mut ipc = state::State::write();
    ipc.visible = !ipc.visible;

    String::new()
}

pub fn view() -> LayerWindow {
    crate::services::log::log_frame("quicksettings");
    let c = content();
    let amane::Size::Fixed(height) = c.height() else {
        unreachable!();
    };

    let visible = state::State::read().visible;

    let a = InputArea {
        x: 0,
        y: 0,
        width: QUICKSETTINGS_MAX_PANEL_WIDTH as i32,
        height: height as i32,
    };

    let mut w = LayerWindow::new()
        .width(QUICKSETTINGS_MAX_PANEL_WIDTH)
        .height(QUICKSETTINGS_MAX_PANEL_HEIGHT)
        .margin(Margin {
            top: 10,
            right: 10,
            ..Default::default()
        })
        .anchor_vertical(amane::Vertical::Top)
        .anchor_horizontal(amane::Horizontal::Right)
        .child(c);

    if visible {
        w = w.click_through().input_region(vec![a]);
    }

    w.visible(visible)
}

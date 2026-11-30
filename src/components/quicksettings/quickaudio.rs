use amane::{Align, Audio, Column, Rectangle, Row, Service, Widget, children};

use crate::{
    components::{
        BoxedWidget, Widgets,
        button::{circular_button, circular_rect},
        fixed_height,
        icon::{contained_icon_circular, glyph_slot, lookup_app_icon},
        label::label,
        mrow::ROW_PADDING,
        quicksettings::{
            QUICKSETTINGS_MAX_CONTENT_WIDTH,
            quickmenu::{MENU_ITEM_HEIGHT, menu_build, menu_item, menu_rect},
            state,
        },
        slider::{slider, state::SliderStates},
        statusicons::audio::audio_icon_string,
    },
    services::{
        audio::{AudioStreams, Stream},
        colors::ColorsService,
    },
};

const SLIDER_ID: &str = "quicksettings-audio-slider";

pub fn audio_item(source: &Stream) -> Rectangle {
    let colors = ColorsService::read();
    let icon = contained_icon_circular(
        lookup_app_icon(source, 28.0).unwrap_or_default(),
        48.0,
        28.0,
    )
    .fill(colors.c.primary_container.value());

    let name = label(source.name.clone());

    let top = Row::new(children!(icon, name))
        .gap(10.0)
        .width(QUICKSETTINGS_MAX_CONTENT_WIDTH);
    let middle = Row::new(children!())
        .gap(10.0)
        .width(QUICKSETTINGS_MAX_CONTENT_WIDTH);

    let column = Column::new(children!(top, middle));
    menu_rect(fixed_height(&column) + MENU_ITEM_HEIGHT).child(column)
}

pub fn audio_menu() -> BoxedWidget {
    let audio = AudioStreams::read();
    let mut items = vec![];

    for x in audio.playback.iter() {
        items.push(audio_item(x));
    }

    menu_build("quicksettings-audio-menu", "Sinks", items, children!())
}

pub fn audio_slider(width: f32, height: f32) -> Row {
    let audio = Audio::read();
    let state = SliderStates::get_state(SLIDER_ID);

    // follows the service unless the user is holding the slider
    let volume_fraction = audio.volume() as f32 / 100.0;
    let value = SliderStates::change_value(SLIDER_ID, volume_fraction, state);
    let icon = audio_icon_string(value * 100.0);

    let menu_btt = circular_button(
        "quicksettings-audio-menu-btt",
        glyph_slot("keyboard_arrow_right", 16.0, None),
        28.0,
        None,
        Some(|| {
            state::State::write()
                .navigator
                .push("quicksettings-audio-menu", audio_menu);
        }),
    );

    let s = slider(width, height, Some(icon), SLIDER_ID, |v| {
        Audio::set_volume((v * 100.0).ceil() as u8);
    });

    Row::new(children!(s, menu_btt))
        .gap(10.0)
        .align(Align::Center)
}

use amane::{Align, Audio, Column, Justify, Rectangle, Row, Service, Widget, children};

use crate::{
    components::{
        BoxedWidget, Widgets,
        button::{circular_button, circular_rect},
        fixed_height, fixed_width,
        icon::{contained_icon_circular, glyph_slot, lookup_app_icon},
        label::{label, label_dimmed},
        mrow::ROW_PADDING,
        quicksettings::{
            QUICKSETTINGS_MAX_CONTENT_WIDTH,
            quickmenu::{MENU_ITEM_HEIGHT, menu_build, menu_item, menu_rect},
            state,
        },
        slider::{SliderColors, change_value, slider, state::SliderStates},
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
        36.0,
        24.0,
    )
    .fill(colors.c.primary_container.value());

    let subtitle = label_dimmed(source.name.clone(), None).size(11.0);
    let title = label(source.media.clone()).elide();

    let audio_icon = glyph_slot(audio_icon_string(source.volume), 18.0, None);
    let colors = ColorsService::read();

    let slider_source = source.clone();
    let slider_id = format!("quicksettings-audio-menu-{}", source.id);
    let slider = slider(
        slider_id.as_ref(),
        QUICKSETTINGS_MAX_CONTENT_WIDTH - 48.0,
        15.0,
        None::<String>,
        Some(SliderColors {
            background: colors.c.surface_container_high.value(),
            ..Default::default()
        }),
        move |v| {
            AudioStreams::set_volume(slider_source.kind, slider_source.id, (v * 100.0) as u32);
        },
    );

    let change_volume = source.volume;
    change_value(slider_id, |s| s.value = change_volume as f32 / 100.0);

    let top = Row::new(children!(icon, Column::new(children!(title, subtitle))))
        .gap(10.0)
        .width(QUICKSETTINGS_MAX_CONTENT_WIDTH - 20.0)
        .align(Align::Center);
    let middle = Row::new(children!(audio_icon, slider))
        .gap(10.0)
        .align(Align::Center)
        .width(QUICKSETTINGS_MAX_CONTENT_WIDTH - 20.0);

    let column = Column::new(children!(top, middle)).gap(10.0);
    menu_rect(fixed_height(&column) + 30.0).child(column)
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

    let s = slider(SLIDER_ID, width, height, Some(icon), None, |v| {
        Audio::set_volume((v * 100.0).ceil() as u8);
    });

    Row::new(children!(s, menu_btt))
        .gap(10.0)
        .align(Align::Center)
}

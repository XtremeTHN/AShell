use amane::{Align, Justify, Row, Weight, children};

use crate::components::{Widgets, button::circular_button, icon::glyph_slot, label::label};

pub const TOPBAR_BUTTON_SIZE: f32 = 28.0;
const SIDE_SLOT_WIDTH: f32 = TOPBAR_BUTTON_SIZE * 2.0 + 5.0;

pub fn navigator_topbar(
    id: &'static str,
    title: &'static str,
    width: f32,
    extra: Option<Widgets>,
    on_back: impl Fn() + 'static,
) -> Row {
    let back_btt = circular_button(
        format!("navigator-{}", id),
        glyph_slot("keyboard_arrow_left", 18.0, None),
        TOPBAR_BUTTON_SIZE,
        None,
        Some(on_back),
    );

    let title = label(title).size(14.0).weight(Weight::Bold);

    let left = Row::new(children!(back_btt))
        .width(SIDE_SLOT_WIDTH)
        .align(Align::Center)
        .justify(Justify::Start);

    let right = Row::new(extra.unwrap_or_default())
        .width(SIDE_SLOT_WIDTH)
        .align(Align::Center)
        .justify(Justify::End)
        .gap(5.0);

    Row::new(children!(left, title, right))
        .align(Align::Center)
        .width(width)
        .justify(Justify::SpaceBetween)
}

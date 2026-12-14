use super::wrap_sized;
use crate::services::colors::ColorsService;
use amane::{Color, Rectangle, Service, Text, Weight};

pub fn paragraph(text: Text, width: f32) -> Rectangle {
    let height = text.height_in(width);
    wrap_sized(text, width, height)
}

// TODO: transition
pub fn dimmed_label(content: impl Into<String>, color: Option<Color>, dim: u8) -> Text {
    let colors = ColorsService::read();
    let mut t: amane::Color = color.unwrap_or(colors.c.on_background.value());
    t.a = dim;

    Text::new(content).color(t).size(12.0).weight(470)
}

pub fn label_dimmed(content: impl Into<String>, color: Option<Color>) -> Text {
    dimmed_label(content, color, 150)
}

pub fn label(content: impl Into<String>) -> Text {
    let colors = ColorsService::read();

    Text::new(content)
        .color(colors.c.on_background.value())
        .size(12.0)
        .weight(Weight::Medium)
}

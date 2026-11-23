use super::State;
use amane::{Color, Layer, LayerWindow, Rectangle, Service};

pub fn view() -> LayerWindow {
    let s = State::read().flick;
    let r = Rectangle::new()
        .width(1920.0)
        .height(1080.0)
        .fill(Color::BLACK);

    LayerWindow::new()
        .width(1920.0)
        .height(1080.0)
        .layer(Layer::Background)
        .child(r)
        .namespace("amane-premed")
        .visible(s)
}

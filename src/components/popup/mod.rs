pub mod menu;
pub mod state;

use amane::{
    Align, Column, InputArea, Layer, LayerWindow, Rectangle, Row, Service, Size, Widget, children,
};

use crate::{
    components::{
        Widgets,
        button::to_button_with_callback,
        icon::{glyph, icon},
        label::label,
        mrow::{height as get_height, width as get_width},
        separator::{Orientation, separator},
    },
    services::colors::ColorsService,
};

fn popup_button(item: &menu::PopupMenuItem) -> Rectangle {
    let mut contents_children = Widgets::new();

    if let Some(icon_name) = item.icon_name.as_ref() {
        contents_children.push(Box::new(
            Rectangle::new()
                .width(24.0)
                .height(35.0)
                .child(glyph(icon_name))
                .align_child(Align::Center, Align::Center),
        ));
    } else if let Some(icon_path) = item.icon_path.as_ref() {
        contents_children.push(Box::new(icon(icon_path, 16.0)));
    }

    contents_children.push(Box::new(label(item.label.clone().unwrap())));
    let contents = Row::new(contents_children).gap(8.0).align(Align::Center);

    let rect = Rectangle::new()
        .width(120.0)
        .height(35.0)
        .child(contents)
        .padding(5.0)
        .radius(12.0)
        .align_child(Align::Start, Align::Center);

    let id = format!("{}:{}", item.owner.as_str(), item.label.as_ref().unwrap());

    let cb = item.callback.clone();
    to_button_with_callback(
        id,
        rect,
        None,
        Some(move || {
            if let Some(callback) = &cb {
                callback();
            }

            state::PopupState::hide();
        }),
        None,
    )
}

pub fn popup() -> (Rectangle, InputArea) {
    let state = state::PopupState::read();
    let mut children: Vec<Box<dyn Widget>> = vec![];

    for x in state.data.iter() {
        match x.role {
            menu::ItemRole::Button => {
                children.push(Box::new(popup_button(x)));
            }
            menu::ItemRole::Separator => {
                children.push(Box::new(separator(Orientation::Horizontal, 110.0)));
            }
        }
    }

    let row = Column::new(children).gap(4.0).align(Align::Center);
    let width = get_width(&row);
    let height = get_height(&row);

    let (x, y) = (state.x.value(), state.y.value());
    let colors = ColorsService::read();
    let rect = Rectangle::new()
        .width(width)
        .height(height)
        .padding(10.0)
        .radius(16.0)
        .fill(colors.c.surface_container.value())
        .child(row)
        .opacity(state.opacity.value())
        .align_child(Align::Center, Align::Center)
        .translate(x, y);

    let Size::Fixed(width) = width else {
        unreachable!()
    };

    let Size::Fixed(height) = height else {
        unreachable!()
    };

    let region = InputArea {
        x: x as i32,
        y: y as i32,
        width: width.ceil() as i32,
        height: height.ceil() as i32,
    };

    (rect, region)
}

pub fn view() -> LayerWindow {
    crate::services::log::log_frame("popup");
    let (pop, region) = popup();
    let shown = {
        let s = state::PopupState::read();
        s.visible || s.opacity.value() > 0.0
    };

    LayerWindow::new()
        .width(1920.0)
        .height(1080.0)
        .layer(Layer::Overlay)
        .click_through()
        .child(pop)
        .visible(shown)
        .namespace("amane-popup")
        .input_region(vec![region])
}

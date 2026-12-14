pub mod state;
pub mod stateful;
// pub mod toggle;

use crate::{
    components::{
        self, BoxedWidget,
        button::state::{ButtonState, ButtonStates},
        label::label,
        mrow::wrap,
    },
    services::colors::{ColorMix, ColorsService},
};

use amane::{Align::Center, Color, Full, Rectangle, Service, Widget};
use std::sync::Arc;

fn handler(id: Arc<str>, c: impl FnOnce(&mut ButtonState)) {
    state::ButtonStates::change_btt_state(id, c);
}

#[derive(Clone, Debug)]
pub struct ButtonColors {
    pub pressed_color: Color,
    pub hovered_color: Color,
    pub idle_color: Color,
}

impl Default for ButtonColors {
    fn default() -> Self {
        let colors = ColorsService::read();
        Self::layered(
            colors.c.surface_container.value(),
            colors.c.on_surface.value(),
        )
    }
}

impl ButtonColors {
    pub fn text() -> Self {
        let colors = ColorsService::read();

        Self {
            pressed_color: colors.c.primary.value(),
            hovered_color: colors.c.primary.value(),
            idle_color: colors.c.secondary.value(),
        }
    }

    pub fn layered(base_color: Color, on_base_color: Color) -> Self {
        Self {
            pressed_color: base_color.mix(on_base_color, 0.12),
            hovered_color: base_color.mix(on_base_color, 0.08),
            idle_color: base_color,
        }
    }

    pub fn toggleable(base_color: Color, on_base_color: Color, active: bool) -> Self {
        let colors = ColorsService::read();

        let (base, layer) = if active {
            (
                colors.c.primary_container.value(),
                colors.c.on_primary_container.value(),
            )
        } else {
            (base_color, on_base_color)
        };

        ButtonColors {
            pressed_color: base.mix(layer, 0.12),
            hovered_color: base.mix(layer, 0.08),
            idle_color: base,
        }
    }
}

fn call_opt<T: Fn() + 'static>(f: Option<&T>) {
    if let Some(f) = f {
        f()
    }
}

pub fn to_stateful_rect_with_callback<
    T: Fn() + 'static,
    C: Fn(ButtonState, Rectangle) -> Rectangle + 'static,
>(
    id: impl Into<Arc<str>>,
    rectangle: Rectangle,
    modify: C,
    on_clicked: Option<T>,
    on_hover: Option<T>,
) -> Rectangle {
    let id = id.into();
    let state = {
        let service = state::ButtonStates::read();
        service.states.get(&id).copied().unwrap_or_default()
    };

    let hover_id = Arc::clone(&id);
    let press_id = Arc::clone(&id);

    let rect = rectangle
        .on_hover(move |hovered| {
            handler(Arc::clone(&hover_id), |s| {
                s.hovered = hovered;
            })
        })
        .on_press(move |_| {
            handler(Arc::clone(&press_id), |s| {
                s.pressed = true;
            });
            call_opt(on_hover.as_ref());
        })
        .on_release(move |_| {
            handler(Arc::clone(&id), |s| s.pressed = false);
            call_opt(on_clicked.as_ref());
        });

    modify(state, rect)
}

pub fn to_button_with_callback<T: Fn() + 'static>(
    id: impl Into<Arc<str>>,
    rectangle: Rectangle,
    colors: Option<ButtonColors>,
    on_clicked: Option<T>,
    on_hover: Option<T>,
) -> Rectangle {
    let colors = colors.unwrap_or_default();
    to_stateful_rect_with_callback(
        id,
        rectangle,
        move |state, rect| {
            let target = if state.pressed {
                colors.pressed_color
            } else if state.hovered {
                colors.hovered_color
            } else {
                colors.idle_color
            };

            rect.fill(target)
        },
        on_clicked,
        on_hover,
    )
}

pub fn to_button(
    id: impl Into<Arc<str>>,
    rectangle: Rectangle,
    colors: Option<ButtonColors>,
) -> Rectangle {
    to_button_with_callback::<fn()>(id, rectangle, colors, None, None)
}

pub fn circular_rect(size: f32) -> Rectangle {
    Rectangle::new()
        .width(size)
        .height(size)
        .align_child(Center, Center)
        .radius(Full)
}

pub fn circular_boxed_button<T: Fn() + 'static>(
    id: impl Into<Arc<str>>,
    child: BoxedWidget,
    size: f32,
    colors: Option<ButtonColors>,
    on_clicked: Option<T>,
) -> Rectangle {
    let r = circular_rect(size).boxed_child(child);
    to_button_with_callback(id, r, colors, on_clicked, None)
}

pub fn circular_button<T: Fn() + 'static>(
    id: impl Into<Arc<str>>,
    child: impl Widget + 'static,
    size: f32,
    colors: Option<ButtonColors>,
    on_clicked: Option<T>,
) -> Rectangle {
    let r = circular_rect(size).child(child);
    to_button_with_callback(id, r, colors, on_clicked, None)
}

pub fn button<T: Fn() + 'static>(
    id: impl Into<Arc<str>>,
    child: impl Widget + 'static,
    height: f32,
    colors: Option<ButtonColors>,
    on_clicked: Option<T>,
) -> Rectangle {
    let r = wrap(child, height).align_child(Center, Center);

    to_button_with_callback(id, r, colors, on_clicked, None)
}

pub fn text_button(
    id: impl Into<Arc<str>>,
    text: impl Into<String>,
    colors: Option<ButtonColors>,
    on_clicked: Option<impl Fn() + 'static>,
) -> Rectangle {
    let btt_id = id.into();
    let state = ButtonStates::get_btt_state(&btt_id);

    let colors = colors.unwrap_or_default();
    let color = if state.hovered {
        colors.pressed_color
    } else {
        colors.idle_color
    };

    to_stateful_rect_with_callback(
        btt_id,
        components::wrap(label(text).color(color)),
        |_, rect| rect,
        on_clicked,
        None,
    )
}

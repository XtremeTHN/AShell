pub mod state;

use amane::{Align, Color, Radius::Full, Rectangle, Row, Service, Stack, Text, Widget, children};

use crate::{components::icon::glyph, services::colors::ColorsService};
use std::{process::id, sync::Arc};

const HANDLE_WIDTH: f32 = 3.0;
const HANDLE_HEIGHT: f32 = 6.0;
const HANDLE_GAP: f32 = 4.0;

const SLIDER_LEFT_RADIUS: f32 = 8.0;
const SLIDER_RIGHT_RADIUS: f32 = 1.0;

#[derive(Clone)]
pub struct SliderColors {
    pub background: Color,
    pub foreground: Color,
    pub pressed_handle: Color,
    pub low_icon: Color,
    pub high_icon: Color,
}

impl Default for SliderColors {
    fn default() -> Self {
        let colors = ColorsService::read();

        Self {
            background: colors.c.surface_container.value(),
            foreground: colors.c.primary.value(),
            pressed_handle: colors.c.primary_container.value(),
            low_icon: colors.c.on_secondary_container.value(),
            high_icon: colors.c.on_primary.value(),
        }
    }
}

fn handle(base_height: f32, id: impl Into<Arc<str>>, pressed: Color, idle: Color) -> Rectangle {
    let state = state::SliderStates::get_state(id);

    let fill = if state.pressed { pressed } else { idle };

    Rectangle::new()
        .width(HANDLE_WIDTH)
        .height(base_height + HANDLE_HEIGHT)
        .fill(fill)
        .radius(Full)
}

fn bar(width: f32, height: f32, _id: impl Into<Arc<str>>, colors: SliderColors) -> Row {
    let id = _id.into();

    let state = state::SliderStates::get_state(id.clone());

    let travel = width - HANDLE_WIDTH;
    let handle_x = state.value * travel;

    let fill_w = (handle_x - HANDLE_GAP).max(0.0);
    let gap = handle_x - fill_w;

    let rect = Rectangle::new()
        .width(fill_w)
        .height(height)
        .fill(colors.foreground)
        .radius_top_left(SLIDER_LEFT_RADIUS)
        .radius_bottom_left(SLIDER_LEFT_RADIUS)
        .radius_top_right(SLIDER_RIGHT_RADIUS)
        .radius_bottom_right(SLIDER_RIGHT_RADIUS);

    Row::new(children!(
        rect,
        handle(height, id, colors.pressed_handle, colors.foreground)
    ))
    .gap(gap)
    .align(Align::Center)
}

pub fn change_value(id: impl Into<Arc<str>>, cb: impl Fn(&mut state::SliderState)) {
    let mut s = state::SliderStates::write();
    let b = s.states.entry(id.into()).or_default();

    cb(b)
}

fn slider_icon(
    id: impl Into<Arc<str>>,
    icon_name: impl Into<String>,
    high: Color,
    low: Color,
) -> Text {
    let state = state::SliderStates::get_state(id);

    let color = { if state.value <= 0.08 { low } else { high } };
    glyph(icon_name).size(16.0).color(color.into())
}

fn background(
    id: impl Into<Arc<str>>,
    width: f32,
    height: f32,
    icon_name: Option<impl Into<String>>,
    foreground: Row,
    colors: SliderColors,
    on_change: impl Fn(f32) + 'static,
) -> Rectangle {
    let id = id.into();
    let mut stack_child: Vec<Box<dyn Widget>> = vec![Box::new(foreground)];

    if let Some(icon) = icon_name {
        stack_child.push(Box::new(
            Rectangle::new()
                .width(24.0)
                .height(height)
                .child(slider_icon(
                    id.clone(),
                    icon,
                    colors.high_icon,
                    colors.low_icon,
                ))
                .align_child(Align::Center, Align::Center)
                .translate(4.0, HANDLE_HEIGHT / 2.0),
        ));
    }

    let press_id = Arc::clone(&id);
    let release_id = Arc::clone(&id);

    Rectangle::new()
        .width(width)
        .height(height)
        .fill(colors.background)
        .child(Stack::new(stack_child))
        .radius(SLIDER_LEFT_RADIUS)
        .align_child(Align::Start, Align::Center)
        .on_press(move |_| {
            change_value(press_id.clone(), |s| s.pressed = true);
        })
        .on_release(move |_| {
            change_value(release_id.clone(), |s| s.pressed = false);
        })
        .on_drag(move |point| {
            let travel = width - HANDLE_WIDTH;
            let v = ((point.x - HANDLE_WIDTH / 2.0) / travel).clamp(0.0, 1.0);

            change_value(id.clone(), |s| s.value = v);
            on_change(v);
        })
}

pub fn slider(
    id: impl Into<Arc<str>>,
    width: f32,
    height: f32,

    icon_name: Option<impl Into<String>>,
    colors: Option<SliderColors>,
    on_change: impl Fn(f32) + 'static,
) -> Rectangle {
    let id = id.into();
    let colors = colors.unwrap_or_default();
    background(
        id.clone(),
        width,
        height,
        icon_name,
        bar(width, height, id, colors.clone()),
        colors,
        on_change,
    )
}

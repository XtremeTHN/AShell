use amane::Service;
use std::{collections::HashMap, sync::Arc};

#[derive(Default, Clone, Copy)]
pub struct SliderState {
    pub(crate) pressed: bool,
    pub(crate) value: f32,
}

#[derive(Default)]
pub struct SliderStates {
    pub states: HashMap<Arc<str>, SliderState>,
}

impl SliderStates {
    pub fn get_state(id: impl Into<Arc<str>>) -> SliderState {
        SliderStates::read()
            .states
            .get(&id.into())
            .cloned()
            .unwrap_or_default()
    }

    pub fn change_value(id: impl Into<Arc<str>>, fraction: f32, state: SliderState) -> f32 {
        if !state.pressed && (state.value - fraction).abs() > 0.005 {
            SliderStates::write()
                .states
                .entry(id.into())
                .or_default()
                .value = fraction;
        }

        if state.pressed { fraction } else { state.value }
    }
}

impl Service for SliderStates {
    fn new() -> Self {
        Default::default()
    }

    fn listen() {}
}

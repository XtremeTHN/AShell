use crate::{
    components::progress::{ProgressColors, battery::battery_progress, state::ProgressStates},
    services::colors::ColorsService,
};
use amane::{Battery, Row, Service};

const PROGRESS_ID: &str = "status-battery";

pub fn battery_icon(width: f32, height: f32) -> Row {
    let battery = Battery::read();
    let colors = ColorsService::read();
    let battery_colors = ProgressColors {
        background: colors.c.surface_container_high.value(),
        ..Default::default()
    };

    let frac = battery.percent() as f32 / 100.0;
    if ProgressStates::get_state(PROGRESS_ID).value != frac {
        ProgressStates::change_value(PROGRESS_ID, frac);
    }

    battery_progress(PROGRESS_ID, Some(battery_colors), width, height, 6.0, 11.0)
}

use amane::{App, LayerWindow, Service};

use crate::services::temps::Temperature;
use crate::services::{backlight, clock};

mod components;
mod paths;
mod process;
mod services;

fn main() {
    let env = env_logger::Env::default().filter_or("LIFT_LOG", "info");
    env_logger::init_from_env(env);

    clock::init_offset();
    drop(clock::Clock::read());
    drop(backlight::Backlight::read());

    Temperature::set_cpu_name("k10temp");
    Temperature::set_gpu_name("amdgpu");

    App::new()
        .window(components::bar::view)
        .window(components::quicksettings::view)
        .window(components::popup::view)
        .window(components::premeditated::view)
        .window(components::premeditated::background::view)
        .window_per_monitor(components::screenshot::view)
        .ipc("bar", components::bar::toggle)
        .ipc("quicksettings", components::quicksettings::toggle)
        .ipc("screenshot", components::screenshot::toggle)
        .ipc("premed", components::premeditated::toggle)
        .font("Roboto")
        .animation_fps_limit(90)
        .run();
}

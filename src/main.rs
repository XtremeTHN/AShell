use amane::{App, Service};

use crate::components::quicksettings::quicknetwork;
use crate::services::temps::Temperature;
use crate::services::{backlight, clock, tray};

mod components;
mod ipc;
mod paths;
mod process;
mod services;

fn main() {
    let env = env_logger::Env::default().filter_or("SHELL_LOG", "info");
    env_logger::init_from_env(env);

    clock::init_offset();
    drop(clock::Clock::read());
    drop(backlight::Backlight::read());
    drop(quicknetwork::Scanner::read());
    drop(tray::StatusNotifierWatcherProperties::read());
    drop(tray::StatusNotifierWatcher::read());

    Temperature::set_cpu_name("k10temp");
    Temperature::set_gpu_name("amdgpu");

    App::new()
        .window(components::quicksettings::view)
        .window(components::popup::view)
        .window(components::notifications::view)
        .window(components::dialog::view)
        .window_per_monitor(components::bar::view)
        .window_per_monitor(components::screenshot::view)
        .ipc("quicksettings", components::quicksettings::toggle)
        .ipc("screenshot", components::screenshot::ipc)
        .ipc("wallpaper-portal", components::portals::wallpaper::ipc)
        .ipc("usb-portal", components::portals::usb::ipc)
        .font("Roboto")
        .animation_fps_limit(90)
        .run();
}

use amane::{Argument, Bus, Service, Value, arguments};
use std::{
    sync::atomic::{AtomicBool, Ordering},
    thread::spawn,
    time::Duration,
};

use crate::services::logind::Target::{Manager, Session};

pub struct Logind {
    system: Bus,
    cancellable: AtomicBool, // session: Bus,
}

#[derive(PartialEq, Eq, PartialOrd, Ord, Clone, Copy)]
enum Target {
    Manager,
    Session,
}

fn manager(method: &str, arguments: &[Argument]) -> Value {
    let login = Logind::read();
    login.system.call(
        "org.freedesktop.login1",
        "/org/freedesktop/login1",
        "org.freedesktop.login1.Manager",
        method,
        arguments,
    )
}

fn session(method: &str, arguments: &[Argument]) -> Value {
    let login = Logind::read();
    login.system.call(
        "org.freedesktop.login1",
        "/org/freedesktop/login1/session/auto",
        "org.freedesktop.login1.Session",
        method,
        arguments,
    )
}

fn exec(target: Target, method: &str, arguments: &[Argument]) -> Value {
    match target {
        Manager => manager(method, arguments),
        Session => session(method, arguments),
    }
}

impl Logind {
    fn can(target: Target, operation: &str) -> bool {
        exec(target, &format!("Can{}", operation), &[]).text() == "yes"
    }

    fn no_check_operation(target: Target, operation: &'static str, timeout: u64, has_args: bool) {
        spawn(move || {
            std::thread::sleep(Duration::from_millis(timeout));
            let cancelled = Logind::read().cancellable.load(Ordering::Relaxed);

            if !cancelled {
                let args = if has_args { arguments!(false) } else { vec![] };
                exec(target, operation, &args);
            } else {
                Self::read().cancellable.store(false, Ordering::Relaxed);
            }
        });
    }

    fn operation(target: Target, operation: &'static str, timeout: u64) {
        let can = Logind::can(target, operation);

        if can {
            // TODO: NOTIFY
            Self::no_check_operation(target, operation, timeout, true);
        } else {
            // TODO: NOTIFY
        }
    }

    pub fn power_off(delay: Option<u64>) {
        Self::operation(Target::Manager, "PowerOff", delay.unwrap_or(1000));
    }

    pub fn reboot(delay: Option<u64>) {
        Self::operation(Target::Manager, "Reboot", delay.unwrap_or(1000));
    }

    pub fn suspend(delay: Option<u64>) {
        Self::operation(Target::Manager, "Suspend", delay.unwrap_or(5000));
    }

    pub fn log_out(delay: Option<u64>) {
        Self::no_check_operation(Target::Session, "Terminate", delay.unwrap_or(1000), false);
    }

    pub fn set_brightness(device: &str, value: u32) {
        session("SetBrightness", &arguments!("backlight", device, value,));
    }

    pub fn cancel() {
        Logind::write().cancellable.store(true, Ordering::Relaxed);
    }
}

impl Service for Logind {
    fn new() -> Self {
        Self {
            system: Bus::system(),
            cancellable: AtomicBool::new(false), // session: Bus::session(),
        }
    }

    // fn listen() {}
}

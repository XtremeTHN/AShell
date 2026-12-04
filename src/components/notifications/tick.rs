use amane::{Notification, Notifications, Service};
use std::time::{Duration, SystemTime};

const POPUP_DURATION: Duration = Duration::from_secs(5);

pub fn is_recent(n: &Notification, now: SystemTime) -> bool {
    // received() is when it arrived, or when the sender last replaced it
    now.duration_since(n.received())
        .map_or(true, |age| age < POPUP_DURATION) // clock went backwards: keep showing it
}

#[derive(Default)]
pub struct PopupTicker {
    shown: Vec<u32>,
}

impl Service for PopupTicker {
    fn new() -> Self {
        Self::default()
    }

    fn interval() -> Duration {
        Duration::from_millis(500) // how late a popup can hide; the default is 1 s
    }

    fn update(&mut self) -> bool {
        let now = SystemTime::now();
        let shown: Vec<u32> = Notifications::read()
            .list()
            .iter()
            .filter(|n| is_recent(n, now))
            .map(|n| n.id())
            .collect();

        if shown != self.shown {
            self.shown = shown;
            true // something expired, so redraw
        } else {
            false
        }
    }
}

// thanks claude for the animations
use std::{
    collections::HashMap,
    time::{Duration, Instant, SystemTime},
};

use amane::{Animation, Easing, Notification, Notifications, Service};

const SHOW_FOR: Duration = Duration::from_secs(5);
const ENTER: Duration = Duration::from_millis(250);
/// Fade-out plus collapse, half each.
const EXIT: Duration = Duration::from_millis(450);

fn is_recent(n: &Notification, now: SystemTime) -> bool {
    now.duration_since(n.received())
        .map_or(true, |age| age < SHOW_FOR)
}

/// How to draw one popup right now. All values are 0.0..=1.0.
pub struct Look {
    pub opacity: f32,
    /// 0 = still sliding in, 1 = in place
    pub slide: f32,
    /// Height of the slot, as a fraction of the card
    pub collapse: f32,
}

struct Entry {
    /// 0 -> 1 when the popup appears
    appear: Animation,
    /// 1 -> 0 when it expires: 1..0.5 fades out, 0.5..0 collapses
    exit: Animation,
    leaving_since: Option<Instant>,
}

#[derive(Default)]
pub struct Popups {
    entries: HashMap<u32, Entry>,
}

/// Smoothstep: starts and ends slowly. Input is clamped to 0..=1.
fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

impl Popups {
    pub fn look(&self, id: u32) -> Option<Look> {
        let e = self.entries.get(&id)?;
        let appear = e.appear.value();
        let exit = e.exit.value();

        let fade = smooth((1.0 - exit) * 2.0); // 0 -> 1 during the first half
        let shrink = smooth((0.5 - exit) * 2.0); // 0 -> 1 during the second half

        Some(Look {
            opacity: appear * (1.0 - fade),
            slide: appear,
            collapse: 1.0 - shrink,
        })
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

impl Service for Popups {
    fn new() -> Self {
        Self::default()
    }

    fn interval() -> Duration {
        Duration::from_millis(100)
    }

    fn update(&mut self) -> bool {
        let now = SystemTime::now();
        let mut changed = false;
        let mut alive: Vec<u32> = Vec::new();

        let daemon = Notifications::read();
        for n in daemon.list() {
            let id = n.id();
            let recent = is_recent(n, now);
            alive.push(id);

            if let Some(e) = self.entries.get_mut(&id) {
                if recent {
                    // replaced while leaving: turn around smoothly
                    if e.leaving_since.take().is_some() {
                        e.exit.to(1.0);
                        changed = true;
                    }
                } else if e.leaving_since.is_none() {
                    e.leaving_since = Some(Instant::now());
                    e.exit.to(0.0);
                    changed = true;
                }
            } else if recent {
                let mut appear = Animation::new(0.0).duration(ENTER);
                appear.to(1.0);
                let exit = Animation::new(1.0).duration(EXIT).easing(Easing::Linear);
                self.entries.insert(
                    id,
                    Entry {
                        appear,
                        exit,
                        leaving_since: None,
                    },
                );
                changed = true;
            }
        }

        let before = self.entries.len();
        self.entries.retain(|id, e| {
            alive.contains(id)
                && e.leaving_since
                    .map_or(true, |t| t.elapsed() < EXIT + Duration::from_millis(100))
        });
        changed || self.entries.len() != before
    }
}

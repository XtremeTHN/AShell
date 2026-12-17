use std::{fmt::Display, path::PathBuf, sync::Arc, time::Duration};

use amane::{Animation, Easing, Service};

use crate::components::screenshot::{PortalTarget, region, window};

pub const FADE: Duration = Duration::from_millis(150);

#[derive(Default, Clone, Copy, PartialEq)]
pub enum Mode {
    #[default]
    Region,
    Fullscreen,
    Window,
}

impl Display for Mode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let o = match self {
            Mode::Fullscreen => "fullscreen",
            Mode::Region => "region",
            Mode::Window => "window",
        };

        f.write_str(o)
    }
}

pub struct ScreenshotState {
    pub mode: Mode,
    pub visible: bool,
    pub ready: bool,
    pub fade: Animation,
    pub portal: Option<Portal>,
}

pub struct Portal {
    pub target: PortalTarget,
    pub path: PathBuf,
    pub interactive: bool,
    pub callback: Arc<dyn Fn() + Send + Sync>,
}

impl ScreenshotState {
    pub fn set_visible(&mut self, visible: bool) {
        self.visible = visible;
        self.fade.to(if visible { 1.0 } else { 0.0 });

        region::reset();
        window::reset();
    }

    pub fn set_ready(ready: bool) {
        if ScreenshotState::read().ready != ready {
            ScreenshotState::write().ready = ready;
        }
    }

    pub fn reset_portal() {
        Self::write().portal = None;
    }

    pub fn present_portal(
        &mut self,
        target: PortalTarget,
        path: PathBuf,
        interactive: bool,
        callback: impl Fn() + 'static + Send + Sync,
    ) {
        self.portal = Some(Portal {
            target,
            path,
            interactive,
            callback: Arc::new(callback),
        });
        self.set_visible(true);
    }

    pub fn visible(&self) -> bool {
        self.visible
    }

    pub fn opacity(&self) -> f32 {
        self.fade.value()
    }
}

impl Service for ScreenshotState {
    fn new() -> Self {
        let fade = Animation::new(0.0).duration(FADE).easing(Easing::Out);

        Self {
            mode: Mode::default(),
            visible: false,
            ready: false,
            portal: None,
            fade,
        }
    }
}

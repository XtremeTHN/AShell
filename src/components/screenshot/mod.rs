pub mod fullscreen;
pub mod region;
pub mod state;
pub mod ui;
pub mod window;

use crate::{components::screenshot::state::ScreenshotState, ipc::Args, paths::pictures};
use amane::Service;
use libwayshot::{LogicalRegion, WayshotConnection};
use time::{OffsetDateTime, macros::format_description};
pub use ui::view;

use image::DynamicImage;
use state::FADE;
use std::{io::Cursor, path::PathBuf, sync::mpsc, thread, time::Duration};
use wl_clipboard_rs::copy::{MimeSource, MimeType, Options, Source};

pub type FindToplevel = Box<dyn Fn(&libwayshot::region::TopLevel) -> bool + Send>;
pub enum Target {
    Region(LogicalRegion),
    Toplevel(FindToplevel),
    All,
}

#[derive(Clone, Copy)]
pub enum PortalTarget {
    Screen = 1,
    Window = 2,
    Area = 4,
    ActiveWindow = 8,
}

impl PortalTarget {
    fn mode(&self) -> Option<state::Mode> {
        match self {
            PortalTarget::Area => Some(state::Mode::Region),
            PortalTarget::Window => Some(state::Mode::Window),
            PortalTarget::Screen => Some(state::Mode::Fullscreen),
            PortalTarget::ActiveWindow => None,
        }
    }
}

impl Target {
    fn needs_overlay_hidden(&self) -> bool {
        !matches!(self, Target::Toplevel(_))
    }
}

pub fn screenshot(target: Target) {
    let wait = if target.needs_overlay_hidden() {
        ScreenshotState::write().set_visible(false);
        Some(FADE + Duration::from_millis(100))
    } else {
        None
    };

    thread::spawn(move || {
        if let Some(d) = wait {
            thread::sleep(d);
        }
        if let Err(e) = capture(target) {
            log::warn!("Screenshot failed: {e}");
        }

        ScreenshotState::write().set_visible(false);
    });
}

fn grab(
    conn: &WayshotConnection,
    target: Target,
) -> Result<DynamicImage, Box<dyn std::error::Error>> {
    Ok(match target {
        Target::Region(region) => conn.screenshot(region, false)?,
        Target::All => conn.screenshot_all(false)?,
        Target::Toplevel(matches) => {
            let toplevels = conn.get_all_toplevels();
            let tl = toplevels
                .iter()
                .filter(|t| t.active)
                .find(|t| matches(t))
                .ok_or("no matching window")?;
            conn.screenshot_toplevel(tl, false)?
        }
    })
}

fn capture(target: Target) -> Result<(), Box<dyn std::error::Error>> {
    let conn = WayshotConnection::new()?;
    let img = grab(&conn, target)?;

    let portal = ScreenshotState::read()
        .portal
        .as_ref()
        .map(|p| (p.path.clone(), p.callback.clone()));

    if let Some((path, callback)) = portal {
        img.save(&path)?;
        callback();
        ScreenshotState::reset_portal();
    } else {
        let mut buffer = vec![];
        img.write_to(Cursor::new(&mut buffer), image::ImageFormat::Png)?;

        let now = OffsetDateTime::now_local().unwrap_or_else(|_| OffsetDateTime::now_utc());
        let fmt =
            format_description!("Screenshot [year]-[month]-[day] at [hour].[minute].[second].png");
        let name = now.format(&fmt)?;

        let path = pictures().ok_or("no pictures directory")?.join(name);
        std::fs::write(&path, &buffer)?;

        // TODO: implement this in amane instead of using wl_clipboard_rs
        let uri = format!("file://{}\n", path.canonicalize()?.display());
        Options::new().copy_multi(vec![
            MimeSource {
                source: Source::Bytes(buffer.into_boxed_slice()),
                mime_type: MimeType::Specific("image/png".into()),
            },
            MimeSource {
                source: Source::Bytes(uri.into_bytes().into_boxed_slice()),
                mime_type: MimeType::Specific("text/uri-list".into()),
            },
        ])?;
    };

    Ok(())
}

pub fn toggle(_: &[String]) -> String {
    let mut state = ScreenshotState::write();
    let visible = state.visible;
    state.set_visible(!visible);

    String::new()
}

pub fn portal(args: &[String]) -> String {
    let [target, path, interactive] = args else {
        unreachable!()
    };
    let parsed = match target.parse::<u32>() {
        Ok(v) => v,
        Err(e) => return e.to_string(),
    };

    let interactive = match interactive.parse::<bool>() {
        Ok(v) => v,
        Err(e) => return e.to_string(),
    };

    let target = match parsed {
        1 => PortalTarget::Screen,
        2 => PortalTarget::Window,
        4 => PortalTarget::Area,
        8 => PortalTarget::ActiveWindow,
        _ => {
            return format!("Invalid target: {}", parsed);
        }
    };

    let path = PathBuf::from(path);
    let (tx, rx) = mpsc::channel::<()>();
    ScreenshotState::write().present_portal(target, path, interactive, move || {
        let _ = tx.clone().send(());
    });

    if let Err(e) = rx.recv() {
        log::warn!("Error while waiting for confirmation in screenshot: {}", e);
        String::from("dismissed")
    } else {
        String::from("done")
    }
}

pub fn ipc(args: &[String]) -> String {
    Args::new(args)
        .add_operation("toggle", 0, toggle)
        .add_operation("portal", 3, portal)
        .parse()
        .unwrap_or_else(|e| e)
}

pub fn default_mode() -> &'static str {
    if region::available() {
        "region"
    } else if window::available() {
        "window"
    } else {
        "fullscreen"
    }
}

use amane::{Rectangle, Row};

use super::{QUICKSETTINGS_MAX_PANEL_WIDTH, TOP_MAX_HEIGHT};
use crate::services::logind::Logind;
use crate::{
    components::{
        button::button,
        icon::glyph,
        mrow::row,
        popup::{menu::PopupMenuItem, state::PopupState},
    },
    process::Notification,
};

const ITEMS_OWNER: &str = "quicksettings-power-btt";

const SCREEN_W: f32 = 1920.0;
const PANEL_MARGIN_RIGHT: f32 = 10.0; // Margin.right in quicksettings::view
const PANEL_MARGIN_TOP: f32 = 10.0; // Margin.top in quicksettings::view
const PANEL_PADDING: f32 = 20.0; // .padding(20.0) in content()
const POPUP_WIDTH: f32 = 140.0; // 120 button + 2 * 10 padding in popup()
const POPUP_GAP: f32 = 4.0;

fn notify(op: &str, cb: impl Fn(Option<u64>) + Send + Sync + 'static) {
    cb(None);

    Notification::new()
        .summary("System")
        .body(format!("The system will {} in 5 seconds", op))
        .action("Skip", move || {
            Logind::cancel();
            cb(Some(0));
        })
        .action("Cancel", || {
            Logind::cancel();
        })
        .app_name("AShell")
        .notify();
}

fn power_btt_menu() -> Rectangle {
    let panel_x = SCREEN_W - QUICKSETTINGS_MAX_PANEL_WIDTH - PANEL_MARGIN_RIGHT;
    let content_right = panel_x + QUICKSETTINGS_MAX_PANEL_WIDTH - PANEL_PADDING;

    let popup_x = content_right - POPUP_WIDTH + 10.0;
    let popup_y = PANEL_MARGIN_TOP + PANEL_PADDING + TOP_MAX_HEIGHT + POPUP_GAP + 15.0;

    button(
        "quicksettings-power-more-bt",
        glyph("keyboard_arrow_down").size(18.0),
        TOP_MAX_HEIGHT,
        None,
        Some(move || {
            PopupState::toggle(
                ITEMS_OWNER,
                vec![
                    PopupMenuItem::new(ITEMS_OWNER)
                        .icon_name("restart_alt")
                        .label("Reboot")
                        .callback(|| {
                            notify("reboot", Logind::reboot);
                        }),
                    PopupMenuItem::new(ITEMS_OWNER)
                        .icon_name("bedtime")
                        .label("Suspend")
                        .callback(|| {
                            notify("suspend", Logind::suspend);
                        }),
                    PopupMenuItem::new(ITEMS_OWNER)
                        .icon_name("logout")
                        .label("Log Out")
                        .callback(|| {
                            notify("logout", Logind::log_out);
                        }),
                ],
                popup_x,
                popup_y,
            )
        }),
    )
}
fn power_btt() -> Rectangle {
    button(
        "quicksettings-power-btt",
        glyph("mode_off_on").size(16.0),
        TOP_MAX_HEIGHT,
        None,
        Some(|| {
            Logind::power_off(None);
        }),
    )
}

pub fn power_group() -> Row {
    row(vec![power_btt(), power_btt_menu()], 10.0)
}

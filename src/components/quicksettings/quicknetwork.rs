use std::iter::Scan;

use amane::{AccessPoint, Align, Justify, Link, Network, Rectangle, Row, Service, children};

use crate::components::Widgets;
use crate::components::button::circular_button;
use crate::components::navigation::top::TOPBAR_BUTTON_SIZE;
use crate::components::quicksettings::quickmenu::menu_item;
use crate::process::network;
use crate::{
    components::{
        BoxedWidget,
        icon::glyph_slot,
        label::label,
        quicksettings::QUICKSETTINGS_MAX_CONTENT_WIDTH,
        statusicons::{
            Compare,
            network::{network_icon_string, wifi_icon_string},
            threshold,
        },
    },
    services::colors::ColorsService,
};

use super::quickbutton::{QuickButton, State};
use super::{
    QUICKSETTINGS_BUTTON_HEIGHT, QUICKSETTINGS_BUTTON_WIDTH, quickmenu::menu_build, state,
};
use std::time::{Duration, Instant};

const SCAN_TIMEOUT: Duration = Duration::from_secs(10);

pub struct Scanner {
    last_scan: f64,
    scanning: bool,
    started: Option<Instant>,
}

impl Scanner {
    /// Call from the refresh button.
    pub fn start() {
        {
            let mut s = Self::write();
            if s.scanning {
                return; // already running
            }
            s.scanning = true;
            s.started = Some(Instant::now());
            s.last_scan = Network::read().last_scan(); // baseline
        } // drop the write lock before calling out
        Network::scan();
    }
}

impl Service for Scanner {
    fn new() -> Self {
        Self {
            last_scan: Network::read().last_scan(),
            scanning: false,
            started: None,
        }
    }

    fn interval() -> Duration {
        Duration::from_millis(500)
    }

    fn update(&mut self) -> bool {
        if !self.scanning {
            return false;
        }
        let current = Network::read().last_scan();
        let timed_out = self.started.is_some_and(|t| t.elapsed() > SCAN_TIMEOUT);

        if current != self.last_scan || timed_out {
            self.last_scan = current;
            self.scanning = false;
            self.started = None;
            return true; // changed, redraw
        }
        false
    }
}

pub fn refresh() -> Rectangle {
    circular_button(
        "quicksettings-network-menu-refresh",
        glyph_slot("wifi_find", 16.0, None),
        TOPBAR_BUTTON_SIZE,
        None,
        Some(|| {}),
    )
}

pub fn access_point(point: &AccessPoint, active: bool) -> Rectangle {
    menu_item(wifi_icon_string(point.strength()), point.ssid(), active)
}

pub fn network_menu() -> BoxedWidget {
    let mut items = Vec::new();
    let net = Network::read();

    let active = find_active_network().map(|a| a.ssid().to_owned());
    for x in net.access_points().iter() {
        items.push(access_point(x, Some(x.ssid()) == active.as_deref()));
    }

    let scanning = Scanner::read().scanning;
    menu_build(
        "quicksettings-network-menu",
        "Network",
        items,
        scanning,
        "wifi_find",
        || {
            Scanner::start();
        },
    )
}

pub fn find_active_network() -> Option<AccessPoint> {
    let net = Network::read();
    net.access_points().iter().find(|a| a.active()).cloned()
}

pub fn quicknetwork() -> Rectangle {
    let net = Network::read();
    let icon_name = network_icon_string();

    let default_title = String::from("Network");
    let title = match net.link() {
        Link::Wifi => find_active_network()
            .map(|a| a.ssid().to_owned())
            .unwrap_or(default_title),
        Link::Wired => String::from("Wired"),
        _ => default_title,
    };

    let subtitle = if net.link() == Link::Wifi && net.strength() > 0 {
        threshold(
            net.strength(),
            &[20, 60],
            vec!["Low", "Medium"],
            "Strong",
            Compare::Less,
        )
    } else if net.connected() {
        "Connected"
    } else {
        "Offline"
    };

    let state = match net.link() {
        Link::Wifi | Link::Wired => {
            if net.connected() {
                State::Active
            } else {
                State::On
            }
        }
        Link::Offline => {
            if net.wifi_enabled() {
                State::On
            } else {
                State::Off
            }
        }
        _ => State::Off,
    };

    QuickButton::new("quicksettings-button-wifi", title)
        .icon(icon_name)
        .size(QUICKSETTINGS_BUTTON_WIDTH, QUICKSETTINGS_BUTTON_HEIGHT)
        .subtitle(subtitle)
        .state(state)
        .on_more(|| {
            state::State::write()
                .navigator
                .push("quicksettings-network-menu", network_menu);
        })
        .on_click(move || network::toggle(state))
        .build()
}

use amane::{AccessPoint, Align, Justify, Link, Network, Rectangle, Row, Service, children};

use crate::components::Widgets;
use crate::components::button::circular_button;
use crate::components::navigation::top::TOPBAR_BUTTON_SIZE;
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

const ROW_PAD: f32 = 10.0;
const ROW_HEIGHT: f32 = 25.0;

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
    let icon = glyph_slot(wifi_icon_string(point.strength()), 16.0, None);
    let ssid = label(point.ssid());
    let connected = glyph_slot("check", 16.0, None);

    let row_left = Row::new(children!(icon, ssid))
        .justify(Justify::Center)
        .align(Align::Center)
        .gap(5.0);

    let mut root_row_children: Widgets = children!(row_left);

    if active {
        root_row_children.push(Box::new(connected));
    }

    let row = Row::new(root_row_children)
        .justify(Justify::SpaceBetween)
        .align(Align::Center)
        .height(ROW_HEIGHT)
        .width(QUICKSETTINGS_MAX_CONTENT_WIDTH - ROW_PAD * 2.0);

    let colors = ColorsService::read();
    Rectangle::new()
        .width(QUICKSETTINGS_MAX_CONTENT_WIDTH)
        .height(ROW_HEIGHT + ROW_PAD * 2.0)
        .fill(colors.c.surface_container.value())
        .align_child(Align::Center, Align::Center)
        .child(row)
}

pub fn network_menu() -> BoxedWidget {
    let mut items = Vec::new();
    let net = Network::read();

    let active = find_active_network().map(|a| a.ssid().to_owned());
    for x in net.access_points().iter() {
        items.push(access_point(x, Some(x.ssid()) == active.as_deref()));
    }

    menu_build(
        "quicksettings-network-menu",
        "Network",
        items,
        Some(children!(refresh())),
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

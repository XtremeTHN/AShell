use amane::{Bluetooth, BluetoothDevice, Rectangle, Row, Service};

use crate::components::{
    BoxedWidget,
    icon::glyph_slot,
    label::label,
    quicksettings::{
        QUICKSETTINGS_BUTTON_HEIGHT, QUICKSETTINGS_BUTTON_WIDTH,
        quickbutton::{QuickButton, State},
        quickmenu::{menu_item, menu_scanner_build},
        state,
    },
};

pub fn bluez_icon_to_material_symbol(icon: &str) -> &'static str {
    match icon {
        "computer" => "computer",
        "phone" => "smartphone",
        "modem" => "router",
        "network-wireless" => "wifi",
        "audio-headset" => "headset_mic",
        "audio-headphones" => "headphones",
        "audio-card" => "speaker",
        "camera-video" => "videocam",
        "camera-photo" => "photo_camera",
        "video-display" => "tv",
        "multimedia-player" => "play_circle",
        "input-keyboard" => "keyboard",
        "input-mouse" => "mouse",
        "input-gaming" => "sports_esports",
        "input-tablet" => "tablet",
        "printer" => "print",
        "scanner" => "scanner",
        _ => "bluetooth",
    }
}

pub fn device(dev: &BluetoothDevice) -> Rectangle {
    menu_item(
        bluez_icon_to_material_symbol(dev.icon()),
        dev.name(),
        dev.connected(),
    )
}

pub fn bluetooth_menu() -> BoxedWidget {
    let mut items = vec![];
    let blue = Bluetooth::read();

    for x in blue.devices().iter() {
        items.push(device(x));
    }
    menu_scanner_build(
        "quicksettings-bluetooth-menu",
        "Bluetooth",
        items,
        Bluetooth::read().scanning(),
        "refresh",
        || {
            let scanning = Bluetooth::read().scanning();
            if scanning {
                Bluetooth::stop_scan();
            } else {
                Bluetooth::start_scan();
            }
        },
    )
}

pub fn active_device() -> Option<BluetoothDevice> {
    let blue = Bluetooth::read();
    blue.devices().iter().find(|d| d.connected()).cloned()
}

pub fn quickbluetooth() -> Rectangle {
    let blue = Bluetooth::read();

    let state: State;
    let icon_name: String;
    let subtitle: String;

    if blue.scanning() {
        icon_name = String::from("bluetooth_searching");
        subtitle = String::from("Searching");
        state = State::On;
    } else if let Some(dev) = active_device() {
        icon_name = dev.icon().to_owned();
        subtitle = dev.name().to_owned();
        state = State::Active;
    } else if blue.available() && blue.powered() {
        icon_name = String::from("bluetooth");
        subtitle = String::from("On");
        state = State::On;
    } else {
        icon_name = String::from("bluetooth_disabled");
        subtitle = String::from("Off");
        state = State::Off;
    };

    QuickButton::new("quicksettings-button-bluetooth", "Bluetooth")
        .icon(icon_name)
        .size(QUICKSETTINGS_BUTTON_WIDTH, QUICKSETTINGS_BUTTON_HEIGHT)
        .subtitle(subtitle)
        .state(state)
        .on_more(|| {
            state::State::write()
                .navigator
                .push("quicksettings-bluetooth-menu", bluetooth_menu)
        })
        .on_click(|| {})
        .build()
}

use std::sync::{Arc, mpsc};

use crate::{
    components::{
        button::circular_rect,
        dialog::{Dialog, DialogState},
        fixed_height,
        icon::{colored_glyph_slot, glyph_slot},
        label::{label, label_dimmed},
        mrow::column,
        portals::get_app_name,
        wrap, wrap_sized, wrap_width,
    },
    ipc::Args,
    services::colors::ColorsService,
};

use amane::{Align, Column, Justify, Rectangle, Row, Service, children};
use serde::Deserialize;

const WIDTH: f32 = 290.0;
const PAD: f32 = 20.0;

#[derive(Deserialize, Debug)]
struct UsbDevice {
    name: String,
    vendor: String,
    writable: bool,
}

enum Status {
    Allowed,
    Dismissed,
}

fn device(dev: &UsbDevice) -> Rectangle {
    let title = label(dev.name.clone());
    let subtitle = label_dimmed(dev.vendor.clone(), None).size(11.0);
    let texts = Column::new(children!(title, subtitle));

    let colors = ColorsService::read();
    let icon_name = if dev.writable { "edit" } else { "edit_off" };
    let writable = glyph_slot(icon_name, 16.0, None);
    let row = Row::new(children!(texts, writable))
        .justify(Justify::SpaceBetween)
        .align(Align::Center)
        .width(WIDTH - PAD);

    let (width, height) = (WIDTH + 10.0, fixed_height(&row) + PAD);
    wrap_sized(row, width, height)
        .fill(colors.c.surface_container_high.value())
        .align_child(Align::Center, Align::Center)
}

fn extra(devices: Arc<Vec<UsbDevice>>) -> Column {
    column(devices.iter().map(device).collect(), 10.0)
}

pub fn show(args: &[String]) -> String {
    let [app_id, data] = args else {
        unreachable!();
    };

    let name = get_app_name(app_id);

    let devices: Vec<UsbDevice> = match serde_json::from_str(data) {
        Ok(d) => d,
        Err(e) => return format!("Failed to parse data: {}", e),
    };

    let devices = Arc::new(devices);
    let (tx, rx) = mpsc::channel();

    let dont_tx = tx.clone();
    Dialog::new(
        "Allow USB?",
        format!("{} wants to access to some usb devices", name),
    )
    .icon("usb")
    .action("portal-usb-do-not-allow-bt", "Don't Allow", move || {
        let _ = dont_tx.send(Status::Dismissed);
        DialogState::close();
    })
    .action("portal-usb-allow-btt", "Allow", move || {
        let _ = tx.send(Status::Allowed);
        DialogState::close();
    })
    .extra_widget(move || extra(devices.clone()), false)
    .width(WIDTH)
    .build();

    match rx.recv() {
        Ok(o) => match o {
            Status::Allowed => String::from("allowed"),
            Status::Dismissed => String::from("dismissed"),
        },
        Err(e) => e.to_string(),
    }
}

pub fn ipc(args: &[String]) -> String {
    Args::new(args)
        .add_operation("show", 2, show)
        .parse()
        .unwrap_or_else(|e| e)
}

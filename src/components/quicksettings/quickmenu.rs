use super::{QUICKSETTINGS_MAX_CONTENT_HEIGHT, QUICKSETTINGS_MAX_CONTENT_WIDTH, state};
use crate::components::button::circular_boxed_button;
use crate::components::loading::loading_indicator;
use crate::components::mrow::column;
use crate::components::navigation::top::TOPBAR_BUTTON_SIZE;
use crate::components::{BoxedWidget, fixed_height, wrap};
use crate::components::{
    Widgets, icon::glyph_slot, label::label, navigation::top::navigator_topbar,
};
use crate::services::colors::ColorsService;
use amane::{Align, Column, Justify, Rectangle, Row, ScrollArea, Service, Widget, children};
// use super::{ROW};

const ROW_PAD: f32 = 10.0;
const ROW_HEIGHT: f32 = 25.0;

pub const MENU_ITEM_HEIGHT: f32 = ROW_HEIGHT + ROW_PAD * 2.0;

pub fn menu_rect(height: f32) -> Rectangle {
    let colors = ColorsService::read();
    Rectangle::new()
        .width(QUICKSETTINGS_MAX_CONTENT_WIDTH)
        .height(height)
        .fill(colors.c.surface_container.value())
        .align_child(Align::Center, Align::Center)
}

pub fn menu_item(icon: impl Into<String>, _label: impl Into<String>, active: bool) -> Rectangle {
    let icon = glyph_slot(icon, 16.0, None);
    let ssid = label(_label);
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

    menu_rect(MENU_ITEM_HEIGHT).child(row)
}

pub fn menu_build(
    id: &'static str,
    title: &'static str,
    items: Vec<Rectangle>,
    extra: Widgets,
) -> Box<dyn Widget + 'static> {
    let topbar = navigator_topbar(
        id,
        title,
        QUICKSETTINGS_MAX_CONTENT_WIDTH,
        Some(extra),
        || {
            state::State::write().navigator.pop();
        },
    );

    let column_points = column(items, 10.0).gap(2.0);

    let scroller_height = fixed_height(&column_points).clamp(0.0, QUICKSETTINGS_MAX_CONTENT_HEIGHT);
    let scroller = ScrollArea::new("quicksettings-quicknetwork-access-points", column_points)
        .width(QUICKSETTINGS_MAX_CONTENT_WIDTH)
        .height(scroller_height);
    let rect = wrap(scroller).clip().radius(8.0);

    Box::new(Column::new(children!(topbar, rect)).gap(20.0))
}

pub fn menu_scanner_build(
    id: &'static str,
    title: &'static str,
    items: Vec<Rectangle>,
    scanning: bool,
    scanner_icon: &'static str,
    scan_callback: impl Fn() + 'static,
) -> Box<dyn Widget + 'static> {
    let btt_child: BoxedWidget = if scanning {
        Box::new(loading_indicator(16.0))
    } else {
        Box::new(glyph_slot(scanner_icon, 16.0, None))
    };

    let scan_btt = circular_boxed_button(
        format!("navigator-scan-btt-{}", id).as_str(),
        btt_child,
        TOPBAR_BUTTON_SIZE,
        None,
        Some(scan_callback),
    );

    menu_build(id, title, items, children!(scan_btt))
}

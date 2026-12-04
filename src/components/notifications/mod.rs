// thanks claude for the animations
mod state;

use amane::{
    Action, Align, Column, Horizontal, InputArea, LayerWindow, Margin, Notification, Notifications,
    Rectangle, Row, Service, Vertical, children,
};

use crate::{
    components::{
        Widgets,
        button::{state::ButtonStates, to_stateful_rect_with_callback},
        fixed_height,
        icon::{
            IconInfo, desktop_icon_path, glyph_slot, icon, lookup_app_icon, lookup_desktop_entry,
        },
        label::{label, label_dimmed, paragraph},
        wrap, wrap_padded, wrap_sized,
    },
    services::{colors::ColorsService, log::log_frame},
};

const SLIDE: f32 = 20.0;
const CARD_GAP: f32 = 10.0;
const CARD_PADDING: f32 = 10.0;
const NOTIFICATIONS_WIDTH: f32 = 400.0;
const NOTIFICATIONS_BODY_WIDTH: f32 = NOTIFICATIONS_WIDTH - CARD_PADDING * 2.0; // 360

pub fn action_btt(id: u32, action: &Action) -> Rectangle {
    let btt_id = format!("notifications-{}-{}", id, action.key());
    let key = action.key().to_owned();

    let state = ButtonStates::get_btt_state(&btt_id);
    let colors = ColorsService::read();
    let color = if state.hovered {
        colors.c.primary.value()
    } else {
        colors.c.secondary.value()
    };

    to_stateful_rect_with_callback(
        btt_id,
        wrap(label(action.label()).color(color)),
        |_, rect| rect,
        Some(move || Notifications::invoke(id, &key)),
        None,
    )
}

pub fn card(notification: &Notification) -> Rectangle {
    let desktop_entry = lookup_desktop_entry(IconInfo::new(
        notification.app_name().to_string(),
        None,
        Some(notification.desktop_entry().to_string()),
        None,
    ));

    let icon = if let Some(entry) = desktop_entry.as_ref()
        && let Some(icon_path) = desktop_icon_path(entry)
    {
        icon(icon_path, 16.0)
    } else {
        glyph_slot("computer", 16.0, None)
    };

    let app_name_content = if notification.app_name() != "" {
        notification.app_name().to_string()
    } else if let Some(entry) = desktop_entry {
        entry.name().to_string()
    } else {
        "Unknown App".to_string()
    };

    let app_name = label(app_name_content);
    let elapsed = label_dimmed("now", None);

    let top = Row::new(children!(icon, app_name, elapsed)).gap(5.0);

    let summary = paragraph(
        label(notification.summary()).wrap(),
        NOTIFICATIONS_BODY_WIDTH,
    );

    let body = paragraph(
        label_dimmed(notification.body().trim(), None).wrap(),
        NOTIFICATIONS_BODY_WIDTH,
    );

    let middle = Column::new(children!(summary, body)).gap(6.0);

    let mut children = children!(top, middle);

    if !notification.actions().is_empty() {
        let mut action_btts = Widgets::new();
        for x in notification.actions() {
            action_btts.push(Box::new(action_btt(notification.id(), x)));
        }

        children.push(Box::new(Row::new(action_btts).gap(20.0)));
    }

    let colors = ColorsService::read();
    let content = Column::new(children).gap(10.0);

    wrap_padded(content, CARD_PADDING)
        .fill(colors.c.surface_container.value())
        .radius(16.0)
        .padding(10.0)
}

pub fn list() -> Column {
    let daemon = Notifications::read();
    let popups = state::Popups::read();
    let mut children: Widgets = vec![];

    for x in daemon.list() {
        if let Some(look) = popups.look(x.id()) {
            let card = card(x);
            let height = fixed_height(&card); // natural height, measure before changing it

            let shown = card
                .opacity(look.opacity)
                .translate(0.0, (look.slide - 1.0) * SLIDE);

            // the slot carries the gap, so the column needs none
            children.push(Box::new(wrap_sized(
                shown,
                NOTIFICATIONS_WIDTH,
                (height + CARD_GAP) * look.collapse,
            )));
        }
    }

    Column::new(children).align(Align::Start)
}

pub fn view() -> LayerWindow {
    let any = !state::Popups::read().is_empty();
    let notification_list = list();

    let mut w = LayerWindow::new()
        .width(NOTIFICATIONS_WIDTH)
        .height(1080.0)
        .margin(Margin {
            top: 10,
            bottom: 0,
            left: 0,
            right: 0,
        })
        .namespace("amane-notifications")
        .anchor_vertical(Vertical::Top)
        .anchor_horizontal(Horizontal::Middle);

    if any {
        let area = InputArea {
            x: 0,
            y: 0,
            width: NOTIFICATIONS_WIDTH as i32,
            height: fixed_height(&notification_list) as i32,
        };
        w = w.input_region(vec![area]);
    }

    w.child(notification_list).visible(any)
}

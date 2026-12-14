use amane::{Align, Column, Image, Justify, Rectangle, Row, Service, Stack, children};
use std::{
    path::PathBuf,
    sync::{
        Arc,
        mpsc::{self, Sender},
    },
};

use crate::{
    components::{
        button::{state::ButtonStates, to_stateful_rect_with_callback},
        dialog::{Dialog, DialogState},
        fixed_width,
        flow::flow,
        icon::{IconInfo, lookup_desktop_entry},
        label::{dimmed_label, label},
        wrap_sized,
    },
    ipc::Args,
    services::{colors::ColorsService, log::log_frame},
};

const WIDTH: f32 = 350.0;
const IMAGE_HEIGHT: f32 = 180.0;

#[derive(Default, Clone, Copy, PartialEq, Eq, Debug)]
enum SetOn {
    #[default]
    Background,
    LockScreen,
    Both,
}

impl SetOn {
    pub const ALL: [SetOn; 3] = [SetOn::Background, SetOn::LockScreen, SetOn::Both];

    pub fn cmd(&self) -> &str {
        match self {
            SetOn::Background => "background",
            SetOn::LockScreen => "lockscreen",
            SetOn::Both => "both",
        }
    }
}

impl std::fmt::Display for SetOn {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = match self {
            Self::Background => "Background",
            Self::LockScreen => "Lock Screen",
            Self::Both => "Both",
        };
        f.write_str(s)
    }
}

#[derive(Default, Clone, Copy, PartialEq, Eq, Debug)]
pub enum ColorScheme {
    Content,
    Expressive,
    Fidelity,
    FruitSalad,
    Monochrome,
    Neutral,
    Rainbow,
    #[default]
    TonalSpot,
    Vibrant,
    Smart,
}

impl ColorScheme {
    pub const ALL: [ColorScheme; 10] = [
        Self::Content,
        Self::Expressive,
        Self::Fidelity,
        Self::FruitSalad,
        Self::Monochrome,
        Self::Neutral,
        Self::Rainbow,
        Self::TonalSpot,
        Self::Vibrant,
        Self::Smart,
    ];

    pub fn cmd(&self) -> &str {
        match self {
            Self::Content => "scheme-content",
            Self::Expressive => "scheme-expressive",
            Self::Fidelity => "scheme-fidelity",
            Self::FruitSalad => "scheme-fruit-salad",
            Self::Monochrome => "scheme-monochrome",
            Self::Neutral => "scheme-neutral",
            Self::Rainbow => "scheme-rainbow",
            Self::TonalSpot => "scheme-tonal-spot",
            Self::Vibrant => "scheme-vibrant",
            Self::Smart => "scheme-smart",
        }
    }
}

impl std::fmt::Display for ColorScheme {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = match self {
            Self::Content => "Content",
            Self::Expressive => "Expressive",
            Self::Fidelity => "Fidelity",
            Self::FruitSalad => "Fruit Salad",
            Self::Monochrome => "Monochrome",
            Self::Neutral => "Neutral",
            Self::Rainbow => "Rainbow",
            Self::TonalSpot => "Tonal Spot",
            Self::Vibrant => "Vibrant",
            Self::Smart => "Smart",
        };
        f.write_str(s)
    }
}

#[derive(Default)]
struct WallpaperState {
    selected_scheme: ColorScheme,
    selected_target: SetOn,
}

impl Service for WallpaperState {
    fn new() -> Self {
        Self::default()
    }
}

impl WallpaperState {
    pub fn set_target(target: SetOn) {
        Self::write().selected_target = target;
    }

    pub fn set_scheme(scheme: ColorScheme) {
        Self::write().selected_scheme = scheme;
    }
}

pub fn chip(
    id: impl Into<Arc<str>>,
    variant: impl ToString,
    selected: bool,
    callback: impl Fn() + 'static,
) -> Rectangle {
    let id: Arc<str> = id.into();
    let _label = label(variant.to_string());

    let width = fixed_width(&_label) + 32.0;

    let colors = ColorsService::read();
    let on = colors.c.secondary_container.value();
    let mut off = on;
    off.a = 0;

    let target = if selected { on } else { off };

    let fill = ButtonStates::animated_fill(Arc::clone(&id), target);

    let r = wrap_sized(_label, width, 32.0)
        .align_child(Align::Center, Align::Center)
        .border(0.5, colors.c.outline_variant.value())
        .radius(8.0)
        .fill(fill);

    to_stateful_rect_with_callback(id, r, |_, r| r, Some(callback), None)
}

pub fn section<W>(title: impl Into<String>, widgets: impl IntoIterator<Item = W>) -> Column
where
    W: amane::Widget + 'static,
{
    let set_on = dimmed_label(title, None, 190);
    let target_chips = flow(widgets, WIDTH, 8.0, 8.0, Justify::Start);

    Column::new(children!(set_on, target_chips)).gap(10.0)
}

pub fn preview(path: &PathBuf) -> Rectangle {
    let color = ColorsService::read().c.background.value();
    Rectangle::new()
        .width(WIDTH)
        .height(IMAGE_HEIGHT)
        .radius(16.0)
        .fill(Image::cover(path).thumbnail(WIDTH as u32, IMAGE_HEIGHT as u32))
        .child(
            Rectangle::new()
                .width(WIDTH)
                .height(15.0)
                .fill(color)
                .radius_top_left(16.0)
                .radius_top_right(16.0)
                .translate(0.0, -1.0),
        )
}

pub fn extra(path: &PathBuf) -> Column {
    log_frame("wallpaper");

    let (current_scheme, current_target) = {
        let s = WallpaperState::read();
        (s.selected_scheme, s.selected_target)
    };

    let preview = preview(path);

    let target_chips_vec = SetOn::ALL.map(|v| {
        chip(
            format!("wallpaper-target-{v}"),
            v,
            v == current_target,
            move || {
                WallpaperState::set_target(v);
            },
        )
    });

    let target_section = section("Select the target:", target_chips_vec);

    let scheme_section = section(
        "Select the color scheme:",
        ColorScheme::ALL.map(|v| {
            chip(
                format!("wallpaper-scheme-{v}"),
                v,
                v == current_scheme,
                move || {
                    WallpaperState::set_scheme(v);
                },
            )
        }),
    );

    Column::new(children!(preview, target_section, scheme_section)).gap(24.0)
}

pub fn show(args: &[String], tx: Sender<String>) -> String {
    let [app_id, _set_on, _path] = args.last_chunk::<3>().unwrap();
    let path = PathBuf::from(_path);

    if !path.exists() {
        return format!("{} does not exist", _path);
    }

    let set_on = match _set_on.as_str() {
        "background" => SetOn::Background,
        "lockscreen" => SetOn::LockScreen,
        "both" => SetOn::Both,
        &_ => {
            return format!("Invalid target: {}", _set_on);
        }
    };

    WallpaperState::set_target(set_on);

    let entry = lookup_desktop_entry(IconInfo::new().prefix(app_id));
    let name = entry
        .map(|e| e.name().to_string())
        .unwrap_or(String::from("An app"));

    let tx_cancel = tx.clone();

    Dialog::new(
        "Change wallpaper",
        format!("{} wants to change your desktop wallpaper", name),
    )
    .icon("wallpaper")
    .action("portals-wallpaper-cancel-btt", "Cancel", move || {
        let _ = tx_cancel.send("cancel".into());
        DialogState::close();
    })
    .action("portals-wallpaper-apply-btt", "Apply", move || {
        let s = WallpaperState::read();
        let _ = tx.send(format!(
            "apply,{},{}",
            s.selected_target.cmd(),
            s.selected_scheme.cmd()
        ));

        DialogState::close();
    })
    .extra_widget(move || extra(&path), false)
    .width(350.0)
    .build();

    String::new()
}

pub fn ipc(args: &[String]) -> String {
    let (tx, rx) = mpsc::channel::<String>();

    let parser = Args::new(args)
        .add_operation("show", 3, move |a| show(a, tx.clone()))
        .parse();

    if let Err(e) = parser {
        e
    } else {
        rx.recv().unwrap_or_else(|_| "cancel".into())
    }
}

// pub fn toggle(args: &[String]) -> String {
//     let Some(op) = args.first() else {
//         return String::from("Invalid operation: [\"toggle\"]");
//     };

//     match op.as_str() {
//         "show" => {}
//         "wait" => {}
//         &_ => {}
//     }

//     if args.len() < 4 {
//         return format!("Insufficient arguments. Expected 3, got {}", args.len() - 1);
//     }
// }

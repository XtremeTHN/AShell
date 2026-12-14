use amane::{Rectangle, Size, Widget};

pub mod bar;
pub mod button;
pub mod dialog;
pub mod flow;
pub mod icon;
pub mod label;
pub mod loading;
pub mod mrow;
pub mod navigation;
pub mod notifications;
pub mod popup;
pub mod portals;
pub mod progress;
pub mod quicksettings;
pub mod screenshot;
pub mod separator;
pub mod slider;
pub mod statusicons;

pub type BoxedWidget = Box<dyn Widget>;
pub type Widgets = Vec<BoxedWidget>;

pub fn fixed(size: Size) -> f32 {
    match size {
        Size::Fixed(f) => f,
        Size::Parent => panic!("idiot"),
    }
}

pub fn fixed_height(child: &dyn Widget) -> f32 {
    fixed(child.height())
}

pub fn fixed_width(child: &dyn Widget) -> f32 {
    fixed(child.width())
}

pub fn wrap_sized(child: impl Widget + 'static, width: f32, height: f32) -> Rectangle {
    Rectangle::new().width(width).height(height).child(child)
}

pub fn wrap_width(child: impl Widget + 'static, width: f32) -> Rectangle {
    Rectangle::new()
        .width(width)
        .height(fixed_height(&child))
        .child(child)
}

pub fn wrap_height(child: impl Widget + 'static, height: f32) -> Rectangle {
    Rectangle::new()
        .width(fixed_width(&child))
        .height(height)
        .child(child)
}

pub fn wrap_padded(child: impl Widget + 'static, padding: f32) -> Rectangle {
    let width = fixed_width(&child) + padding * 2.0;
    let height = fixed_height(&child) + padding * 2.0;
    wrap_sized(child, width, height)
}

pub fn wrap(child: impl Widget + 'static) -> Rectangle {
    Rectangle::new()
        .width(fixed_width(&child))
        .height(fixed_height(&child))
        .child(child)
}

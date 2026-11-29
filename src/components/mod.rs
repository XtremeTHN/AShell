use amane::{Rectangle, Size, Widget};

pub mod bar;
pub mod button;
pub mod icon;
pub mod label;
pub mod loading;
pub mod mrow;
pub mod navigation;
pub mod popup;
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
        Size::Parent => unreachable!("idiot"),
    }
}

pub fn fixed_height(child: &impl Widget) -> f32 {
    fixed(child.height())
}

pub fn fixed_width(child: &impl Widget) -> f32 {
    fixed(child.width())
}

pub fn wrap(child: impl Widget + 'static) -> Rectangle {
    Rectangle::new()
        .width(fixed_width(&child))
        .height(fixed_height(&child))
        .child(child)
}

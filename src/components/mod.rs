use amane::Widget;

pub mod bar;
pub mod button;
pub mod icon;
pub mod label;
pub mod mrow;
pub mod navigation;
pub mod popup;
pub mod premeditated;
pub mod progress;
pub mod quicksettings;
pub mod screenshot;
pub mod separator;
pub mod slider;
pub mod statusicons;

pub type Widgets = Vec<Box<dyn Widget>>;

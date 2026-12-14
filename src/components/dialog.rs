use std::sync::Arc;

use amane::{
    Align, Column, InputArea, Justify, LayerWindow, Rectangle, Row, Service, Widget, children,
};

use crate::{
    components::{
        BoxedWidget, Widgets,
        button::{ButtonColors, text_button},
        fixed_height, fixed_width,
        icon::glyph_slot,
        label::{label, label_dimmed, paragraph},
        wrap, wrap_padded,
    },
    services::colors::ColorsService,
};

pub type DialogCallback = Arc<dyn Fn() + 'static + Send + Sync>;
pub type Builder = Box<dyn Fn() -> Rectangle + 'static + Send + Sync>;
pub type ExtraBuilder = Box<dyn Fn() -> BoxedWidget + Send + Sync + 'static>;

pub const PADDING: f32 = 24.0;

pub struct DialogAction {
    id: Arc<str>,
    label: &'static str,
    callback: DialogCallback,
}

pub struct Dialog {
    icon_name: Option<String>,
    title: String,
    body: String,
    extra_widget: Option<ExtraBuilder>,
    actions: Vec<DialogAction>,
    width: f32,
}

pub struct DialogState {
    current: Option<Builder>,
    visible: bool,
}

impl Service for DialogState {
    fn new() -> Self {
        Self {
            current: None,
            visible: false,
        }
    }
}

impl DialogState {
    pub fn present(builder: impl Fn() -> Rectangle + Sync + Send + 'static) {
        let mut s = Self::write();
        s.visible = true;
        s.current = Some(Box::new(builder));
    }

    pub fn set_visible(visible: bool) {
        Self::write().visible = visible;
    }
}

impl Dialog {
    pub fn new(title: impl Into<String>, body: impl Into<String>) -> Self {
        Self {
            icon_name: None,
            title: title.into(),
            body: body.into(),
            extra_widget: None,
            actions: Vec::new(),
            width: 300.0,
        }
    }

    pub fn icon(mut self, icon_name: impl Into<String>) -> Self {
        self.icon_name = Some(icon_name.into());
        self
    }

    pub fn extra_widget<W>(
        mut self,
        factory: impl Fn() -> W + Send + Sync + 'static,
        _with_separators: bool,
    ) -> Self
    where
        W: Widget + 'static,
    {
        self.extra_widget = Some(Box::new(move || Box::new(factory()) as BoxedWidget));
        self
    }

    pub fn action(
        mut self,
        id: impl Into<Arc<str>>,
        label: &'static str,
        callback: impl Fn() + 'static + Send + Sync,
    ) -> Self {
        self.actions.push(DialogAction {
            id: id.into(),
            label,
            callback: Arc::new(callback),
        });
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    pub fn build(self) {
        DialogState::present(move || {
            let padded_width = self.width - (PADDING * 2.0);
            let title = wrap(label(self.title.clone()).size(20.0));
            let mut children = Widgets::new();

            if let Some(icon_name) = self.icon_name.as_ref() {
                let icon = glyph_slot(icon_name, 32.0, None);
                children.push(Box::new(icon));
            }

            children.push(Box::new(title));

            let mut top = Column::new(children).gap(16.0).width(padded_width);

            if self.icon_name.is_some() {
                top = top.align(Align::Center);
            }

            let plain = label_dimmed(self.body.clone(), None);

            let body: BoxedWidget = if fixed_width(&plain) <= padded_width {
                // Fits on one line: natural width, so the column centers it
                Box::new(plain)
            } else {
                // Too long: wrap it (lines will be left-aligned, see below)
                Box::new(paragraph(plain.wrap(), padded_width))
            };

            let texts_children: Widgets = vec![Box::new(top), body];

            let mut texts = Column::new(texts_children).gap(16.0);

            if self.icon_name.is_some() {
                texts = texts.align(Align::Center).justify(Justify::Center);
            }

            let button_colors = ButtonColors::text();

            let mut buttons = Widgets::new();
            for action in self.actions.iter() {
                let cb = action.callback.clone();
                buttons.push(Box::new(text_button(
                    action.id.clone(),
                    action.label,
                    Some(button_colors.clone()),
                    Some(move || cb()),
                )));
            }

            let actions = Row::new(buttons)
                .gap(25.0)
                .width(self.width)
                .justify(Justify::End);

            let mut content_children = Widgets::new();
            content_children.push(Box::new(texts));
            if let Some(extra) = self.extra_widget.as_ref() {
                content_children.push(extra());
            }
            content_children.push(Box::new(actions));

            let content = Column::new(content_children).gap(24.0).align(Align::Center);

            let colors = ColorsService::read();

            wrap_padded(content, PADDING)
                .fill(colors.c.surface_container.value())
                .align_child(Align::Center, Align::Center)
                .radius(24.0)
        });
    }
}

pub fn view() -> LayerWindow {
    let state = DialogState::read();
    let builder = state.current.as_ref();
    let visible = state.visible;
    let mut window = LayerWindow::new().width(1920.0).height(1080.0);

    if let Some(cb) = builder {
        let mut widget = cb();

        let width = fixed_width(&widget);
        let height = fixed_height(&widget);

        let x = (1920.0 / 2.0) - width / 2.0;
        let y = (1080.0 / 2.0) - height / 2.0;
        widget = widget.translate(x, y);

        let area = InputArea {
            x: x as i32,
            y: y as i32,
            width: width as i32,
            height: height as i32,
        };

        window = window.child(widget).input_region(vec![area]);
    }

    window.visible(visible)
}

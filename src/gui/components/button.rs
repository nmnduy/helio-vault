use gpui::*;

#[derive(Clone, Copy, PartialEq)]
pub enum ButtonVariant {
    Primary,
    Secondary,
    Danger,
}

impl ButtonVariant {
    fn bg_color(&self) -> Hsla {
        match self {
            ButtonVariant::Primary => rgb(0x0066cc).into(),
            ButtonVariant::Secondary => rgb(0x666666).into(),
            ButtonVariant::Danger => rgb(0xcc3333).into(),
        }
    }

    fn hover_color(&self) -> Hsla {
        match self {
            ButtonVariant::Primary => rgb(0x0077ee).into(),
            ButtonVariant::Secondary => rgb(0x777777).into(),
            ButtonVariant::Danger => rgb(0xdd4444).into(),
        }
    }
}

pub fn button(
    label: impl Into<SharedString>,
    variant: ButtonVariant,
    on_click: impl Fn(&mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let label: SharedString = label.into();
    let bg_color = variant.bg_color();
    let hover_color = variant.hover_color();

    div()
        .id(label.clone())
        .flex()
        .flex_row()
        .items_center()
        .justify_center()
        .gap_2()
        .px_4()
        .py_2()
        .bg(bg_color)
        .rounded_md()
        .cursor_pointer()
        .hover(|style| style.bg(hover_color))
        .on_mouse_down(MouseButton::Left, move |_, window, cx| on_click(window, cx))
        .child(
            div()
                .text_sm()
                .font_weight(FontWeight::MEDIUM)
                .text_color(rgb(0xffffff))
                .child(label.clone()),
        )
}

use gpui::*;

pub struct TextInput {
    focus_handle: FocusHandle,
    content: SharedString,
    placeholder: SharedString,
    is_password: bool,
}

impl TextInput {
    pub fn new(cx: &mut Context<Self>, placeholder: impl Into<SharedString>) -> Self {
        Self {
            focus_handle: cx.focus_handle(),
            content: "".into(),
            placeholder: placeholder.into(),
            is_password: false,
        }
    }

    pub fn password(mut self) -> Self {
        self.is_password = true;
        self
    }

    pub fn set_content(&mut self, content: impl Into<SharedString>, cx: &mut Context<Self>) {
        self.content = content.into();
        cx.notify();
    }

    pub fn content(&self) -> SharedString {
        self.content.clone()
    }

    fn handle_input(&mut self, text: &str, cx: &mut Context<Self>) {
        self.content = format!("{}{}", self.content, text).into();
        cx.notify();
    }

    fn handle_backspace(&mut self, cx: &mut Context<Self>) {
        let content = self.content.to_string();
        if !content.is_empty() {
            let mut chars: Vec<char> = content.chars().collect();
            chars.pop();
            self.content = chars.into_iter().collect::<String>().into();
            cx.notify();
        }
    }
}

impl Render for TextInput {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let is_focused = self.focus_handle.is_focused(window);
        let display_text = if self.content.is_empty() {
            self.placeholder.clone()
        } else if self.is_password {
            "•".repeat(self.content.len()).into()
        } else {
            self.content.clone()
        };

        let text_color = if self.content.is_empty() {
            rgb(0x999999)
        } else {
            rgb(0xffffff)
        };

        div()
            .id("text-input")
            .track_focus(&self.focus_handle)
            .cursor(CursorStyle::IBeam)
            .px_3()
            .py_2()
            .bg(rgb(0x1a1a1a))
            .border_1()
            .border_color(if is_focused { rgb(0x0066cc) } else { rgb(0x444444) })
            .rounded_md()
            .on_mouse_down(MouseButton::Left, cx.listener(|this, _event, window, _cx| {
                this.focus_handle.focus(window);
            }))
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, _window, cx| {
                // Handle text input from key_char
                if let Some(key_char) = event.keystroke.key_char.as_ref() {
                    // Only add printable characters (not control characters)
                    if !key_char.chars().any(|c| c.is_control()) {
                        this.handle_input(key_char, cx);
                    }
                }

                // Handle special keys
                match event.keystroke.key.as_ref() {
                    "backspace" => this.handle_backspace(cx),
                    _ => {}
                }
            }))
            .child(
                div()
                    .text_sm()
                    .text_color(text_color)
                    .child(display_text),
            )
    }
}

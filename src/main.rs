use gpui::{App, Context, QuitMode, TaskExt, Window, WindowOptions, div, prelude::*, rgb};

struct MyApp;

impl Render for MyApp {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .bg(rgb(0x181818))
            .text_color(rgb(0xffffff))
            .text_xl()
            .child("My first GPUI app")
    }
}

fn main() {
    gpui_platform::application()
        .with_quit_mode(QuitMode::LastWindowClosed)
        .run(|cx: &mut App| {
            cx.open_window(WindowOptions::default(), |_, cx| cx.new(|_| MyApp))
                .detach_and_log_err(cx);

            cx.activate(true);
        });
}

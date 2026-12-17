
use gpui::{
    App, AppContext, Bounds, Context, IntoElement, ParentElement,
    QuitMode, Render, SharedString, Styled, TaskExt, Window,
    WindowBounds, WindowOptions, div, px, rgb, size,
};

use gpui_platform::application;

struct ForgeUI {
    message: SharedString,
}

impl Render for ForgeUI {
    fn render(
        &mut self,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .flex_col()
            .justify_center()
            .items_center()
            .gap_4()
            .bg(rgb(0x1e1e2e))
            .text_color(rgb(0xcdd6f4))
            .child(
                div()
                    .text_3xl()
                    .child("ForgeUI")
            )
            .child(
                div()
                    .text_lg()
                    .child(self.message.clone())
            )
            .child(
                div()
                    .text_sm()
                    .text_color(rgb(0x89b4fa))
                    .child("Visual GPUI Designer")
            )
    }
}

fn main() {
    application()
        .with_quit_mode(QuitMode::LastWindowClosed)
        .run(|cx: &mut App| {
            let bounds = Bounds::centered(
                None,
                size(px(1100.0), px(750.0)),
                cx,
            );

            cx.open_window(
                WindowOptions {
                    window_bounds: Some(
                        WindowBounds::Windowed(bounds)
                    ),
                    ..Default::default()
                },
                |_, cx| {
                    cx.new(|_| ForgeUI {
                        message: "Entorno GPUI iniciado correctamente".into(),
                    })
                },
            )
            .detach_and_log_err(cx);

            cx.activate(true);
        });
}

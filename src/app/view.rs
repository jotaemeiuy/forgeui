use gpui::{
    App, AppContext, Bounds, Context, IntoElement, ParentElement, QuitMode, Render, Styled,
    TaskExt, Window, WindowBounds, WindowOptions, div, px, rgb, size,
};
use gpui_platform::application;

use super::{ForgeUI, inspector, palette, status, toolbar, workspace};

impl Render for ForgeUI {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let window_size = window.bounds().size;
        let width = window_size.width.as_f32();
        let palette_width = (width * 0.15).clamp(160.0, 240.0);
        let inspector_width = (width * 0.21).clamp(220.0, 300.0);
        let tree_height = (window_size.height.as_f32() * 0.2).clamp(110.0, 180.0);
        let root = &self.editor.document().root;
        let selected_id = self.editor.selected_widget();

        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(rgb(0x1e1e2e))
            .text_color(rgb(0xcdd6f4))
            .child(toolbar::render(cx))
            .child(
                div()
                    .flex()
                    .flex_1()
                    .child(palette::render(&self.registry, palette_width, cx))
                    .child(workspace::render(root, selected_id, tree_height, cx))
                    .child(inspector::render(root, selected_id, inspector_width, cx)),
            )
            .child(status::render(&self.status))
    }
}

pub(super) fn run() {
    application()
        .with_quit_mode(QuitMode::LastWindowClosed)
        .run(|cx: &mut App| {
            let bounds = Bounds::centered(None, size(px(1360.0), px(860.0)), cx);
            cx.open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    is_movable: true,
                    is_resizable: true,
                    window_min_size: Some(size(px(960.0), px(600.0))),
                    ..Default::default()
                },
                |_, cx| cx.new(|_| ForgeUI::new()),
            )
            .detach_and_log_err(cx);
            cx.activate(true);
        });
}

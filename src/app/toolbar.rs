use gpui::{
    AnyElement, Context, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, div, rgb,
};

use super::ForgeUI;

pub(super) fn render(cx: &mut Context<ForgeUI>) -> AnyElement {
    div()
        .h(gpui::px(48.0))
        .flex_shrink_0()
        .flex()
        .items_center()
        .px_4()
        .gap_3()
        .bg(rgb(0x181825))
        .border_b_1()
        .border_color(rgb(0x45475a))
        .child(div().text_lg().text_color(rgb(0xcba6f7)).child("ForgeUI"))
        .child(
            div()
                .px_3()
                .py_1()
                .rounded_md()
                .bg(rgb(0x313244))
                .text_sm()
                .text_color(rgb(0x89b4fa))
                .child("Visual GPUI Designer"),
        )
        .child(div().flex_1())
        .child(
            div()
                .px_3()
                .py_1()
                .rounded_md()
                .bg(rgb(0x313244))
                .text_sm()
                .child("Undo")
                .id("undo")
                .on_click(cx.listener(|this, _, _, cx| {
                    this.undo();
                    cx.notify();
                })),
        )
        .child(
            div()
                .px_3()
                .py_1()
                .rounded_md()
                .bg(rgb(0x313244))
                .text_sm()
                .child("Redo")
                .id("redo")
                .on_click(cx.listener(|this, _, _, cx| {
                    this.redo();
                    cx.notify();
                })),
        )
        .child(
            div()
                .px_3()
                .py_1()
                .rounded_md()
                .bg(rgb(0x45475a))
                .text_sm()
                .text_color(rgb(0xf38ba8))
                .child("Delete")
                .id("delete-selected")
                .on_click(cx.listener(|this, _, _, cx| {
                    this.delete_selected();
                    cx.notify();
                })),
        )
        .child(div().text_sm().child("Design Mode"))
        .into_any_element()
}

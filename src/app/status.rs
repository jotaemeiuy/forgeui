use gpui::{AnyElement, IntoElement, ParentElement, Styled, div, rgb};

pub(super) fn render(status: &str) -> AnyElement {
    div()
        .h(gpui::px(26.0))
        .flex_shrink_0()
        .flex()
        .items_center()
        .px_3()
        .bg(rgb(0x181825))
        .border_t_1()
        .border_color(rgb(0x45475a))
        .child(
            div()
                .text_xs()
                .text_color(rgb(0x9399b2))
                .child(status.to_owned()),
        )
        .into_any_element()
}

use forgeui_model::WidgetNode;
use gpui::{AnyElement, IntoElement, ParentElement, Styled, div, rgb};

use super::property_text;

pub(super) fn render_window(node: &WidgetNode, child_area: AnyElement) -> AnyElement {
    div()
        .w_full()
        .flex()
        .flex_col()
        .rounded_lg()
        .border_1()
        .border_color(rgb(0x585b70))
        .bg(rgb(0x11111b))
        .child(
            div()
                .flex()
                .items_center()
                .px_4()
                .py_2()
                .rounded_tl_md()
                .rounded_tr_md()
                .bg(rgb(0x313244))
                .text_sm()
                .text_color(rgb(0xcdd6f4))
                .child(property_text(node, "title", "Window")),
        )
        .child(div().w_full().p_4().child(child_area))
        .into_any_element()
}

pub(super) fn render_container(child_area: AnyElement) -> AnyElement {
    div()
        .w_full()
        .flex()
        .flex_col()
        .gap_2()
        .p_3()
        .rounded_md()
        .border_1()
        .border_color(rgb(0x45475a))
        .bg(rgb(0x242436))
        .child(div().text_xs().text_color(rgb(0x89b4fa)).child("Container"))
        .child(child_area)
        .into_any_element()
}

pub(super) fn render_unsupported(node: &WidgetNode, child_area: AnyElement) -> AnyElement {
    div()
        .w_full()
        .px_3()
        .py_2()
        .rounded_md()
        .border_1()
        .border_color(rgb(0xf9e2af))
        .text_color(rgb(0xf9e2af))
        .child(format!("Unsupported widget: {}", node.widget_type.0))
        .child(child_area)
        .into_any_element()
}

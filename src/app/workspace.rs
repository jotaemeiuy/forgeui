use forgeui_model::{WidgetId, WidgetNode};
use gpui::{
    AnyElement, Context, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, div, px, rgb,
};

use super::{ForgeUI, canvas, tree};

pub(super) fn render(
    root: &WidgetNode,
    selected_id: Option<WidgetId>,
    tree_height: f32,
    cx: &mut Context<ForgeUI>,
) -> AnyElement {
    div()
        .flex()
        .flex_1()
        .flex_shrink_1()
        .flex_col()
        .p_3()
        .gap_3()
        .child(section_title("Design Canvas"))
        .child(
            div()
                .id("design-canvas")
                .flex_1()
                .p_4()
                .rounded_md()
                .bg(rgb(0x181825))
                .border_1()
                .border_color(rgb(0x45475a))
                .overflow_y_scroll()
                .flex()
                .flex_col()
                .gap_2()
                .child(canvas::render(root, selected_id, cx)),
        )
        .child(section_title("Document Tree"))
        .child(
            div()
                .id("document-tree")
                .h(px(tree_height))
                .flex_shrink_0()
                .p_2()
                .rounded_md()
                .bg(rgb(0x181825))
                .border_1()
                .border_color(rgb(0x45475a))
                .overflow_y_scroll()
                .child(tree::render(root, selected_id, cx)),
        )
        .into_any_element()
}

fn section_title(title: &'static str) -> impl IntoElement {
    div()
        .text_size(px(16.0))
        .text_color(rgb(0xcba6f7))
        .child(title)
}

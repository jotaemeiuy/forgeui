use forgeui_model::{WidgetId, WidgetNode};
use gpui::{AnyElement, Context, IntoElement, ParentElement, Styled, div, px, rgb};

use super::{ForgeUI, document, inspector_properties};

pub(super) fn render(
    root: &WidgetNode,
    selected_id: Option<WidgetId>,
    width: f32,
    cx: &mut Context<ForgeUI>,
) -> AnyElement {
    let content = selected_id
        .and_then(|id| document::find_node(root, id))
        .map(|node| inspector_properties::render(node, selected_id.unwrap(), cx))
        .unwrap_or_else(|| {
            div()
                .text_sm()
                .text_color(rgb(0x9399b2))
                .child("No widget selected.")
                .into_any_element()
        });

    div()
        .w(px(width))
        .flex_shrink_0()
        .flex()
        .flex_col()
        .gap_3()
        .p_3()
        .bg(rgb(0x181825))
        .border_l_1()
        .border_color(rgb(0x45475a))
        .child(
            div()
                .text_size(px(16.0))
                .text_color(rgb(0xcba6f7))
                .child("Inspector"),
        )
        .child(content)
        .into_any_element()
}

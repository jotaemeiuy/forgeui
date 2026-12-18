use forgeui_model::{WidgetId, WidgetNode};
use gpui::{
    AnyElement, Context, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, div, px, rgb,
};

use super::{ForgeUI, document};

pub(super) fn render(
    root: &WidgetNode,
    selected_id: Option<WidgetId>,
    cx: &mut Context<ForgeUI>,
) -> AnyElement {
    let mut nodes = Vec::new();
    document::collect_nodes(root, 0, &mut nodes);
    let rows = nodes.into_iter().map(|(id, name, depth)| {
        let selected = selected_id == Some(id);
        div()
            .flex()
            .items_center()
            .px_2()
            .py_1()
            .ml(px(depth as f32 * 12.0))
            .rounded_md()
            .bg(if selected {
                rgb(0x45475a)
            } else {
                rgb(0x313244)
            })
            .text_color(rgb(0xcdd6f4))
            .child(name)
            .id(format!("tree-{id:?}"))
            .on_click(cx.listener(move |this, _, _, cx| {
                this.editor.select_widget(Some(id));
                cx.notify();
            }))
    });

    div()
        .flex()
        .flex_col()
        .gap_1()
        .children(rows)
        .into_any_element()
}

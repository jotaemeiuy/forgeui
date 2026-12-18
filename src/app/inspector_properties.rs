use forgeui_core::EditorCommand;
use forgeui_model::{PropertyValue, WidgetId, WidgetNode};
use gpui::{
    AnyElement, Context, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, div, rgb,
};

use super::ForgeUI;

pub(super) fn render(
    node: &WidgetNode,
    selected_id: WidgetId,
    cx: &mut Context<ForgeUI>,
) -> AnyElement {
    let rows = node.properties.iter().map(|(name, value)| {
        let value_text = format!("{value:?}");
        let mut row = div()
            .flex()
            .flex_col()
            .gap_1()
            .py_2()
            .border_b_1()
            .border_color(rgb(0x45475a))
            .child(
                div()
                    .text_sm()
                    .text_color(rgb(0x89b4fa))
                    .child(name.clone()),
            )
            .child(div().text_sm().text_color(rgb(0xcdd6f4)).child(value_text));
        if let PropertyValue::Boolean(current) = value {
            row = row.child(boolean_toggle(name, *current, selected_id, cx));
        }
        row
    });

    div()
        .flex()
        .flex_col()
        .gap_2()
        .child(
            div()
                .text_lg()
                .text_color(rgb(0xcba6f7))
                .child(node.widget_type.0.clone()),
        )
        .children(rows)
        .into_any_element()
}

fn boolean_toggle(
    name: &str,
    current: bool,
    selected_id: WidgetId,
    cx: &mut Context<ForgeUI>,
) -> impl IntoElement {
    let property_name = name.to_owned();
    div()
        .mt_1()
        .px_2()
        .py_1()
        .rounded_md()
        .bg(rgb(0x313244))
        .text_sm()
        .child(if current { "Set false" } else { "Set true" })
        .id(format!("property-{name}-{current}"))
        .on_click(cx.listener(move |this, _, _, cx| {
            let command = EditorCommand::ChangeProperty {
                widget_id: selected_id,
                property: property_name.clone(),
                value: PropertyValue::Boolean(!current),
            };
            match this.editor.execute_validated(&command, &this.registry) {
                Ok(true) => {
                    this.status = format!("Changed '{property_name}'.");
                    cx.notify();
                }
                Ok(false) => {}
                Err(error) => {
                    this.status = format!("Cannot change property: {error:?}.");
                    cx.notify();
                }
            }
        }))
}

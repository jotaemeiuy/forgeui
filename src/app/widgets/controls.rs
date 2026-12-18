use forgeui_model::{PropertyValue, WidgetNode};
use gpui::{AnyElement, IntoElement, ParentElement, Styled, div, rgb};

use super::property_text;

pub(super) fn render_label(node: &WidgetNode) -> AnyElement {
    div()
        .w_full()
        .flex()
        .items_center()
        .px_3()
        .py_2()
        .text_color(rgb(0xcdd6f4))
        .child(property_text(node, "text", "Label"))
        .into_any_element()
}

pub(super) fn render_button(node: &WidgetNode) -> AnyElement {
    let enabled = matches!(
        node.properties.get("enabled"),
        None | Some(PropertyValue::Boolean(true))
    );
    div()
        .flex()
        .items_center()
        .justify_center()
        .px_4()
        .py_2()
        .rounded_md()
        .bg(if enabled {
            rgb(0x89b4fa)
        } else {
            rgb(0x45475a)
        })
        .text_color(if enabled {
            rgb(0x1e1e2e)
        } else {
            rgb(0x9399b2)
        })
        .child(property_text(node, "text", "Button"))
        .into_any_element()
}

pub(super) fn render_text_input(node: &WidgetNode) -> AnyElement {
    let value = property_text(node, "value", "");
    let (display, color) = if value.is_empty() {
        (
            property_text(node, "placeholder", "Enter text..."),
            rgb(0x6c7086),
        )
    } else {
        (value, rgb(0xcdd6f4))
    };
    div()
        .w_full()
        .px_3()
        .py_2()
        .rounded_md()
        .border_1()
        .border_color(rgb(0x585b70))
        .bg(rgb(0x181825))
        .text_color(color)
        .child(display)
        .into_any_element()
}

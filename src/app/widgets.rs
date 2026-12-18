mod containers;
mod controls;

use forgeui_model::{PropertyValue, WidgetNode};

pub(super) fn property_text(node: &WidgetNode, name: &str, fallback: &str) -> String {
    match node.properties.get(name) {
        Some(PropertyValue::String(value) | PropertyValue::Enumeration(value)) => value.clone(),
        Some(PropertyValue::Boolean(value)) => value.to_string(),
        Some(PropertyValue::Integer(value)) => value.to_string(),
        Some(PropertyValue::Float(value)) => value.to_string(),
        Some(PropertyValue::Color(value)) => value.clone(),
        Some(PropertyValue::Dimension(value)) => value.to_string(),
        None => fallback.to_owned(),
    }
}

pub(super) fn render_widget_body(
    node: &WidgetNode,
    child_area: gpui::AnyElement,
) -> gpui::AnyElement {
    match node.widget_type.0.as_str() {
        "Window" => containers::render_window(node, child_area),
        "Container" => containers::render_container(child_area),
        "Label" => controls::render_label(node),
        "Button" => controls::render_button(node),
        "TextInput" => controls::render_text_input(node),
        _ => containers::render_unsupported(node, child_area),
    }
}

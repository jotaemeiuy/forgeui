use forgeui_model::{WidgetId, WidgetNode, WidgetType};
use forgeui_widgets::WidgetRegistry;

pub(super) fn collect_nodes(
    node: &WidgetNode,
    depth: usize,
    output: &mut Vec<(WidgetId, String, usize)>,
) {
    output.push((node.id, node.widget_type.0.clone(), depth));
    for child in &node.children {
        collect_nodes(child, depth + 1, output);
    }
}

pub(super) fn find_node(node: &WidgetNode, id: WidgetId) -> Option<&WidgetNode> {
    if node.id == id {
        return Some(node);
    }
    node.children.iter().find_map(|child| find_node(child, id))
}

pub(super) fn find_insert_parent(
    node: &WidgetNode,
    selected_id: Option<WidgetId>,
    widget_type: &WidgetType,
    registry: &WidgetRegistry,
) -> Option<WidgetId> {
    if let Some(selected) = selected_id.and_then(|id| find_node(node, id)) {
        if registry
            .get(&selected.widget_type)
            .is_some_and(|definition| definition.allows_child(widget_type))
        {
            return Some(selected.id);
        }
    }
    find_first_parent_accepting(node, widget_type, registry)
}

fn find_first_parent_accepting(
    node: &WidgetNode,
    widget_type: &WidgetType,
    registry: &WidgetRegistry,
) -> Option<WidgetId> {
    if registry
        .get(&node.widget_type)
        .is_some_and(|definition| definition.allows_child(widget_type))
    {
        return Some(node.id);
    }
    node.children
        .iter()
        .find_map(|child| find_first_parent_accepting(child, widget_type, registry))
}

pub(super) fn category_rank(category: &str) -> u8 {
    match category {
        "Windows" => 0,
        "Containers" => 1,
        "Controls" => 2,
        "Input" => 3,
        _ => 4,
    }
}

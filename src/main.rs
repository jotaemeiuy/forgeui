use gpui::{
    App, AppContext, Bounds, Context, InteractiveElement, IntoElement, ParentElement, QuitMode,
    Render, StatefulInteractiveElement, Styled, TaskExt, Window, WindowBounds, WindowOptions, div,
    px, rgb, size,
};

use gpui_platform::application;

use forgeui_core::EditorState;
use forgeui_model::{UiDocument, WidgetId, WidgetNode, WidgetType};
use forgeui_widgets::WidgetRegistry;

struct ForgeUI {
    editor: EditorState,
    registry: WidgetRegistry,
}

impl ForgeUI {
    fn new() -> Self {
        let label =
            WidgetNode::new(WidgetType::label()).with_property("text", "Welcome to ForgeUI");

        let button = WidgetNode::new(WidgetType::button())
            .with_property("text", "Click me")
            .with_property("enabled", true);

        let container = WidgetNode::new(WidgetType::container())
            .with_child(label)
            .with_child(button);

        let root = WidgetNode::new(WidgetType::window())
            .with_property("title", "My Application")
            .with_child(container);

        Self {
            editor: EditorState::new(UiDocument::new("Main Window", root)),
            registry: WidgetRegistry::with_builtins(),
        }
    }
}

fn collect_nodes(node: &WidgetNode, depth: usize, output: &mut Vec<(WidgetId, String, usize)>) {
    output.push((node.id, node.widget_type.0.clone(), depth));

    for child in &node.children {
        collect_nodes(child, depth + 1, output);
    }
}

fn find_node(node: &WidgetNode, id: WidgetId) -> Option<&WidgetNode> {
    if node.id == id {
        return Some(node);
    }

    for child in &node.children {
        if let Some(found) = find_node(child, id) {
            return Some(found);
        }
    }

    None
}

fn category_rank(category: &str) -> u8 {
    match category {
        "Windows" => 0,
        "Containers" => 1,
        "Controls" => 2,
        "Input" => 3,
        _ => 4,
    }
}

impl Render for ForgeUI {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let selected_id = self.editor.selected_widget();

        let mut nodes = Vec::new();
        collect_nodes(&self.editor.document().root, 0, &mut nodes);

        let mut palette_items: Vec<(String, String)> = self
            .registry
            .iter()
            .map(|definition| {
                (
                    format!("{:?}", definition.category),
                    definition.display_name.clone(),
                )
            })
            .collect();

        palette_items.sort_by(|(category_a, name_a), (category_b, name_b)| {
            category_rank(category_a)
                .cmp(&category_rank(category_b))
                .then_with(|| name_a.cmp(name_b))
        });

        let mut palette_groups: Vec<(String, Vec<String>)> = Vec::new();

        for (category, name) in palette_items {
            if let Some((last_category, names)) = palette_groups.last_mut() {
                if last_category == &category {
                    names.push(name);
                    continue;
                }
            }
            palette_groups.push((category, vec![name]));
        }

        let selected_info = selected_id.and_then(|id| {
            find_node(&self.editor.document().root, id).map(|node| {
                (
                    node.widget_type.0.clone(),
                    node.properties
                        .iter()
                        .map(|(name, value)| (name.clone(), format!("{:?}", value)))
                        .collect::<Vec<_>>(),
                )
            })
        });

        let tree_rows: Vec<_> = nodes
            .iter()
            .map(|(id, name, depth)| {
                let id = *id;
                let name = name.clone();
                let depth = *depth;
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
            })
            .collect();

        let canvas_rows: Vec<_> = nodes
            .iter()
            .map(|(id, name, depth)| {
                let id = *id;
                let name = name.clone();
                let depth = *depth;
                let selected = selected_id == Some(id);

                div()
                    .flex()
                    .items_center()
                    .ml(px(depth as f32 * 24.0))
                    .my_1()
                    .p_3()
                    .rounded_md()
                    .border_1()
                    .border_color(if selected {
                        rgb(0x89b4fa)
                    } else {
                        rgb(0x45475a)
                    })
                    .bg(if selected {
                        rgb(0x313b52)
                    } else {
                        rgb(0x313244)
                    })
                    .text_color(rgb(0xcdd6f4))
                    .child(name)
                    .id(format!("canvas-{id:?}"))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.editor.select_widget(Some(id));
                        cx.notify();
                    }))
            })
            .collect();

        let inspector_content = match selected_info {
            Some((widget_type, properties)) => {
                let property_rows: Vec<_> = properties
                    .into_iter()
                    .map(|(name, value)| {
                        div()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .py_2()
                            .border_b_1()
                            .border_color(rgb(0x45475a))
                            .child(div().text_sm().text_color(rgb(0x89b4fa)).child(name))
                            .child(div().text_sm().text_color(rgb(0xcdd6f4)).child(value))
                    })
                    .collect();

                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(div().text_lg().text_color(rgb(0xcba6f7)).child(widget_type))
                    .children(property_rows)
            }

            None => div()
                .text_sm()
                .text_color(rgb(0x9399b2))
                .child("No widget selected."),
        };

        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(rgb(0x1e1e2e))
            .text_color(rgb(0xcdd6f4))
            // Toolbar
            .child(
                div()
                    .h(px(48.0))
                    .flex()
                    .items_center()
                    .px_4()
                    .gap_4()
                    .bg(rgb(0x181825))
                    .border_b_1()
                    .border_color(rgb(0x45475a))
                    .child(div().text_lg().text_color(rgb(0xcba6f7)).child("ForgeUI"))
                    .child(
                        div()
                            .text_sm()
                            .text_color(rgb(0x9399b2))
                            .child("Visual GPUI Designer"),
                    )
                    .child(div().flex_1())
                    .child(div().text_sm().child("Design Mode")),
            )
            // Main workspace
            .child(
                div()
                    .flex()
                    .flex_1()
                    // Widget palette
                    .child(
                        div()
                            .w(px(190.0))
                            .flex()
                            .flex_col()
                            .gap_3()
                            .p_3()
                            .bg(rgb(0x181825))
                            .border_r_1()
                            .border_color(rgb(0x45475a))
                            .child(
                                div()
                                    .text_size(px(16.0))
                                    .text_color(rgb(0xcba6f7))
                                    .child("Widget Palette"),
                            )
                            .children(palette_groups.into_iter().map(|(category, names)| {
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap_1()
                                    .py_1()
                                    .child(
                                        div().text_xs().text_color(rgb(0x89b4fa)).child(category),
                                    )
                                    .children(names.into_iter().map(|name| {
                                        div()
                                            .text_sm()
                                            .px_2()
                                            .py_1()
                                            .rounded_md()
                                            .bg(rgb(0x313244))
                                            .child(name)
                                    }))
                            })),
                    )
                    // Design canvas and document tree
                    .child(
                        div()
                            .flex()
                            .flex_1()
                            .flex_col()
                            .p_3()
                            .gap_3()
                            .child(
                                div()
                                    .text_size(px(16.0))
                                    .text_color(rgb(0xcba6f7))
                                    .child("Design Canvas"),
                            )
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
                                    .children(canvas_rows),
                            )
                            .child(
                                div()
                                    .text_size(px(16.0))
                                    .text_color(rgb(0xcba6f7))
                                    .child("Document Tree"),
                            )
                            .child(
                                div()
                                    .id("document-tree")
                                    .h(px(145.0))
                                    .p_2()
                                    .rounded_md()
                                    .bg(rgb(0x181825))
                                    .border_1()
                                    .border_color(rgb(0x45475a))
                                    .flex()
                                    .flex_col()
                                    .gap_1()
                                    .overflow_y_scroll()
                                    .children(tree_rows),
                            ),
                    )
                    // Property inspector
                    .child(
                        div()
                            .w(px(250.0))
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
                            .child(inspector_content),
                    ),
            )
            // Status bar
            .child(
                div()
                    .h(px(26.0))
                    .flex()
                    .items_center()
                    .px_3()
                    .bg(rgb(0x181825))
                    .border_t_1()
                    .border_color(rgb(0x45475a))
                    .child(div().text_xs().text_color(rgb(0x9399b2)).child("Ready")),
            )
    }
}

fn main() {
    application()
        .with_quit_mode(QuitMode::LastWindowClosed)
        .run(|cx: &mut App| {
            let bounds = Bounds::centered(None, size(px(1200.0), px(800.0)), cx);

            cx.open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    ..Default::default()
                },
                |_, cx| cx.new(|_| ForgeUI::new()),
            )
            .detach_and_log_err(cx);

            cx.activate(true);
        });
}

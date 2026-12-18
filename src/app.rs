mod actions;
mod canvas;
mod document;
mod inspector;
mod inspector_properties;
mod palette;
mod status;
mod toolbar;
mod tree;
mod view;
mod widgets;
mod workspace;

use forgeui_core::EditorState;
use forgeui_model::{UiDocument, WidgetNode, WidgetType};
use forgeui_widgets::WidgetRegistry;

struct ForgeUI {
    editor: EditorState,
    registry: WidgetRegistry,
    status: String,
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
            status: "Ready".to_owned(),
        }
    }
}

pub(crate) fn run() {
    view::run();
}

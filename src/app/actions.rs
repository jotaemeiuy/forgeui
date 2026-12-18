use forgeui_core::EditorCommand;
use forgeui_model::{WidgetNode, WidgetType};

use super::{ForgeUI, document};

impl ForgeUI {
    pub(super) fn insert_widget(&mut self, widget_type: WidgetType) {
        let Some(parent_id) = document::find_insert_parent(
            &self.editor.document().root,
            self.editor.selected_widget(),
            &widget_type,
            &self.registry,
        ) else {
            self.status = format!("No valid parent for '{}'.", widget_type.0);
            return;
        };

        let mut widget = WidgetNode::new(widget_type.clone());
        if let Some(definition) = self.registry.get(&widget_type) {
            for property in &definition.properties {
                widget
                    .properties
                    .insert(property.name.clone(), property.default_value.clone());
            }
        }
        let index = document::find_node(&self.editor.document().root, parent_id)
            .map_or(0, |parent| parent.children.len());
        let command = EditorCommand::InsertWidget {
            parent_id,
            index,
            widget,
        };

        match self.editor.execute_validated(&command, &self.registry) {
            Ok(true) => self.status = format!("Inserted '{}'.", widget_type.0),
            Ok(false) => self.status = "The widget was not changed.".to_owned(),
            Err(error) => self.status = format!("Cannot insert '{}': {error:?}.", widget_type.0),
        }
    }

    pub(super) fn delete_selected(&mut self) {
        let Some(widget_id) = self.editor.selected_widget() else {
            self.status = "Select a widget to delete.".to_owned();
            return;
        };
        let command = EditorCommand::DeleteWidget { widget_id };
        match self.editor.execute_validated(&command, &self.registry) {
            Ok(true) => self.status = "Widget deleted.".to_owned(),
            Ok(false) => {}
            Err(error) => self.status = format!("Cannot delete widget: {error:?}."),
        }
    }

    pub(super) fn undo(&mut self) {
        self.status = if self.editor.undo() {
            "Undid the last change.".to_owned()
        } else {
            "Nothing to undo.".to_owned()
        };
    }

    pub(super) fn redo(&mut self) {
        self.status = if self.editor.redo() {
            "Redid the last change.".to_owned()
        } else {
            "Nothing to redo.".to_owned()
        };
    }
}

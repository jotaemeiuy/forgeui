mod command;
mod editor;
mod history;

pub use command::{CommandError, EditorCommand};
pub use editor::EditorState;

#[cfg(test)]
mod tests {
    use crate::{CommandError, EditorCommand, EditorState};
    use forgeui_model::{UiDocument, WidgetId, WidgetNode};
    use forgeui_widgets::WidgetRegistry;

    fn sample_document() -> UiDocument {
        let root = WidgetNode::new("Window")
            .with_child(WidgetNode::new("Container").with_child(WidgetNode::new("Button")));

        UiDocument::new("Test document", root)
    }

    #[test]
    fn editor_starts_without_selection_or_history() {
        let editor = EditorState::new(sample_document());

        assert_eq!(editor.selected_widget(), None);
        assert!(!editor.can_undo());
        assert!(!editor.can_redo());
    }

    #[test]
    fn selects_existing_widget() {
        let mut editor = EditorState::new(sample_document());
        let id = editor.document().root.children[0].id;

        assert!(editor.select_widget(Some(id)));
        assert_eq!(editor.selected_widget(), Some(id));
    }

    #[test]
    fn rejects_unknown_widget_selection() {
        let mut editor = EditorState::new(sample_document());
        let unknown_id = WidgetId::new();

        assert!(!editor.select_widget(Some(unknown_id)));
        assert_eq!(editor.selected_widget(), None);
    }

    #[test]
    fn clears_selection() {
        let mut editor = EditorState::new(sample_document());
        let id = editor.document().root.id;

        assert!(editor.select_widget(Some(id)));
        editor.clear_selection();

        assert_eq!(editor.selected_widget(), None);
    }

    #[test]
    fn edit_can_be_undone_and_redone() {
        let mut editor = EditorState::new(sample_document());

        assert!(editor.edit(|document| {
            document.name = "Modified document".to_owned();
        }));

        assert_eq!(editor.document().name, "Modified document");
        assert!(editor.can_undo());

        assert!(editor.undo());
        assert_eq!(editor.document().name, "Test document");
        assert!(editor.can_redo());

        assert!(editor.redo());
        assert_eq!(editor.document().name, "Modified document");
    }

    #[test]
    fn unchanged_edit_does_not_create_history() {
        let mut editor = EditorState::new(sample_document());

        assert!(!editor.edit(|_| {}));
        assert!(!editor.can_undo());
    }

    #[test]
    fn new_edit_after_undo_clears_redo_history() {
        let mut editor = EditorState::new(sample_document());

        editor.edit(|document| {
            document.name = "First change".to_owned();
        });

        assert!(editor.undo());
        assert!(editor.can_redo());

        editor.edit(|document| {
            document.name = "Second change".to_owned();
        });

        assert!(!editor.can_redo());
        assert_eq!(editor.document().name, "Second change");
    }

    #[test]
    fn opening_document_resets_history_and_selection() {
        let mut editor = EditorState::new(sample_document());
        let id = editor.document().root.id;

        editor.select_widget(Some(id));
        editor.edit(|document| {
            document.name = "Modified".to_owned();
        });

        editor.open_document(UiDocument::new(
            "Another document",
            WidgetNode::new("Window"),
        ));

        assert_eq!(editor.document().name, "Another document");
        assert_eq!(editor.selected_widget(), None);
        assert!(!editor.can_undo());
        assert!(!editor.can_redo());
    }

    #[test]
    fn removing_selected_widget_clears_selection() {
        let mut editor = EditorState::new(sample_document());
        let selected_id = editor.document().root.children[0].id;

        assert!(editor.select_widget(Some(selected_id)));

        editor.edit(|document| {
            document.root.children.clear();
        });

        assert_eq!(editor.selected_widget(), None);
    }

    #[test]
    fn validated_command_accepts_allowed_child() {
        let mut editor = EditorState::new(sample_document());
        let registry = WidgetRegistry::with_builtins();

        let parent_id = editor.document().root.children[0].id;

        let command = EditorCommand::InsertWidget {
            parent_id,
            index: 0,
            widget: WidgetNode::new("Button"),
        };

        assert_eq!(editor.execute_validated(&command, &registry), Ok(true));

        assert_eq!(editor.document().root.children[0].children.len(), 2);
    }

    #[test]
    fn validated_command_rejects_forbidden_child() {
        let mut editor = EditorState::new(sample_document());
        let registry = WidgetRegistry::with_builtins();

        let button_id = editor.document().root.children[0].children[0].id;

        let command = EditorCommand::InsertWidget {
            parent_id: button_id,
            index: 0,
            widget: WidgetNode::new("Label"),
        };

        let original = editor.document().clone();

        assert_eq!(
            editor.execute_validated(&command, &registry),
            Err(CommandError::ValidationFailed)
        );

        assert_eq!(editor.document(), &original);
        assert!(!editor.can_undo());
    }

    #[test]
    fn validated_command_rejects_unknown_widget_type() {
        let mut editor = EditorState::new(sample_document());
        let registry = WidgetRegistry::with_builtins();

        let parent_id = editor.document().root.children[0].id;

        let command = EditorCommand::InsertWidget {
            parent_id,
            index: 0,
            widget: WidgetNode::new("UnknownWidget"),
        };

        assert_eq!(
            editor.execute_validated(&command, &registry),
            Err(CommandError::ValidationFailed)
        );
    }

    #[test]
    fn validation_can_be_run_on_current_document() {
        let editor = EditorState::new(sample_document());
        let registry = WidgetRegistry::with_builtins();

        let report = editor.validate(&registry);

        assert!(report.is_valid());
        assert_eq!(report.error_count(), 0);
    }

    #[test]
    fn validated_command_preserves_redo_history_on_failure() {
        let mut editor = EditorState::new(sample_document());
        let registry = WidgetRegistry::with_builtins();

        editor.edit(|document| {
            document.name = "Modified".to_owned();
        });

        assert!(editor.undo());
        assert!(editor.can_redo());

        let button_id = editor.document().root.children[0].children[0].id;

        let command = EditorCommand::InsertWidget {
            parent_id: button_id,
            index: 0,
            widget: WidgetNode::new("Label"),
        };

        assert_eq!(
            editor.execute_validated(&command, &registry),
            Err(CommandError::ValidationFailed)
        );

        assert!(editor.can_redo());
        assert_eq!(editor.document().name, "Test document");
    }
}

use std::collections::HashSet;

use forgeui_model::{Layout, PropertyValue, UiDocument, WidgetId, WidgetNode};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CommandError {
    WidgetNotFound(WidgetId),
    ParentNotFound(WidgetId),
    RootOperationNotAllowed,
    InvalidIndex { index: usize, child_count: usize },
    DuplicateWidgetId(WidgetId),
    MoveIntoDescendant,
    ValidationFailed,
}
/// An explicit operation that can modify a UI document.
#[derive(Debug, Clone, PartialEq)]
pub enum EditorCommand {
    InsertWidget {
        parent_id: WidgetId,
        index: usize,
        widget: WidgetNode,
    },
    DeleteWidget {
        widget_id: WidgetId,
    },
    MoveWidget {
        widget_id: WidgetId,
        new_parent_id: WidgetId,
        index: usize,
    },
    ChangeProperty {
        widget_id: WidgetId,
        property: String,
        value: PropertyValue,
    },
    ChangeLayout {
        widget_id: WidgetId,
        layout: Option<Layout>,
    },
}

impl EditorCommand {
    pub fn execute(&self, document: &mut UiDocument) -> Result<(), CommandError> {
        match self {
            Self::InsertWidget {
                parent_id,
                index,
                widget,
            } => {
                ensure_unique_ids(&document.root, widget)?;
                insert_child(&mut document.root, *parent_id, *index, widget.clone())
            }

            Self::DeleteWidget { widget_id } => {
                if document.root.id == *widget_id {
                    return Err(CommandError::RootOperationNotAllowed);
                }

                remove_widget(&mut document.root, *widget_id)
                    .map(|_| ())
                    .ok_or(CommandError::WidgetNotFound(*widget_id))
            }

            Self::MoveWidget {
                widget_id,
                new_parent_id,
                index,
            } => {
                if document.root.id == *widget_id {
                    return Err(CommandError::RootOperationNotAllowed);
                }

                let widget = find_widget(&document.root, *widget_id)
                    .cloned()
                    .ok_or(CommandError::WidgetNotFound(*widget_id))?;

                if find_widget(&document.root, *new_parent_id).is_none() {
                    return Err(CommandError::ParentNotFound(*new_parent_id));
                }

                if contains_id(&widget, *new_parent_id) {
                    return Err(CommandError::MoveIntoDescendant);
                }

                let removed = remove_widget(&mut document.root, *widget_id)
                    .ok_or(CommandError::WidgetNotFound(*widget_id))?;

                insert_child(&mut document.root, *new_parent_id, *index, removed)
            }

            Self::ChangeProperty {
                widget_id,
                property,
                value,
            } => {
                let widget = find_widget_mut(&mut document.root, *widget_id)
                    .ok_or(CommandError::WidgetNotFound(*widget_id))?;

                widget.properties.insert(property.clone(), value.clone());
                Ok(())
            }

            Self::ChangeLayout { widget_id, layout } => {
                let widget = find_widget_mut(&mut document.root, *widget_id)
                    .ok_or(CommandError::WidgetNotFound(*widget_id))?;

                widget.layout = layout.clone();
                Ok(())
            }
        }
    }
}

fn find_widget(node: &WidgetNode, id: WidgetId) -> Option<&WidgetNode> {
    if node.id == id {
        return Some(node);
    }

    node.children
        .iter()
        .find_map(|child| find_widget(child, id))
}

fn find_widget_mut(node: &mut WidgetNode, id: WidgetId) -> Option<&mut WidgetNode> {
    if node.id == id {
        return Some(node);
    }

    node.children
        .iter_mut()
        .find_map(|child| find_widget_mut(child, id))
}

fn contains_id(node: &WidgetNode, id: WidgetId) -> bool {
    node.id == id || node.children.iter().any(|child| contains_id(child, id))
}

fn ensure_unique_ids(
    document_root: &WidgetNode,
    new_widget: &WidgetNode,
) -> Result<(), CommandError> {
    fn collect_ids(node: &WidgetNode, ids: &mut HashSet<WidgetId>) -> Result<(), CommandError> {
        if !ids.insert(node.id) {
            return Err(CommandError::DuplicateWidgetId(node.id));
        }

        for child in &node.children {
            collect_ids(child, ids)?;
        }

        Ok(())
    }

    let mut existing_ids = HashSet::new();
    collect_ids(document_root, &mut existing_ids)?;

    let mut new_ids = HashSet::new();
    collect_ids(new_widget, &mut new_ids)?;

    if let Some(duplicate) = new_ids.iter().find(|id| existing_ids.contains(id)) {
        return Err(CommandError::DuplicateWidgetId(*duplicate));
    }

    Ok(())
}

fn insert_child(
    node: &mut WidgetNode,
    parent_id: WidgetId,
    index: usize,
    child: WidgetNode,
) -> Result<(), CommandError> {
    if node.id == parent_id {
        if index > node.children.len() {
            return Err(CommandError::InvalidIndex {
                index,
                child_count: node.children.len(),
            });
        }

        node.children.insert(index, child);
        return Ok(());
    }

    for existing_child in &mut node.children {
        if contains_id(existing_child, parent_id) {
            return insert_child(existing_child, parent_id, index, child);
        }
    }

    Err(CommandError::ParentNotFound(parent_id))
}

fn remove_widget(node: &mut WidgetNode, id: WidgetId) -> Option<WidgetNode> {
    if let Some(index) = node.children.iter().position(|child| child.id == id) {
        return Some(node.children.remove(index));
    }

    for child in &mut node.children {
        if contains_id(child, id) {
            return remove_widget(child, id);
        }
    }

    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::EditorState;

    fn sample_document() -> UiDocument {
        UiDocument::new(
            "Command test",
            WidgetNode::new("Window").with_child(WidgetNode::new("Container")),
        )
    }

    #[test]
    fn inserts_widget() {
        let mut editor = EditorState::new(sample_document());
        let parent_id = editor.document().root.children[0].id;

        let command = EditorCommand::InsertWidget {
            parent_id,
            index: 0,
            widget: WidgetNode::new("Button"),
        };

        assert_eq!(editor.execute(&command), Ok(true));
        assert_eq!(editor.document().root.children[0].children.len(), 1);
        assert!(editor.can_undo());
    }

    #[test]
    fn deletes_widget() {
        let mut editor = EditorState::new(sample_document());
        let widget_id = editor.document().root.children[0].id;

        let command = EditorCommand::DeleteWidget { widget_id };

        assert_eq!(editor.execute(&command), Ok(true));
        assert!(editor.document().root.children.is_empty());
    }

    #[test]
    fn rejects_deleting_root() {
        let mut editor = EditorState::new(sample_document());
        let root_id = editor.document().root.id;

        let command = EditorCommand::DeleteWidget { widget_id: root_id };

        assert_eq!(
            editor.execute(&command),
            Err(CommandError::RootOperationNotAllowed)
        );
    }

    #[test]
    fn changes_widget_property() {
        let mut editor = EditorState::new(sample_document());
        let widget_id = editor.document().root.id;

        let command = EditorCommand::ChangeProperty {
            widget_id,
            property: "title".to_owned(),
            value: PropertyValue::String("Main window".to_owned()),
        };

        assert_eq!(editor.execute(&command), Ok(true));
        assert_eq!(
            editor.document().root.properties.get("title"),
            Some(&PropertyValue::String("Main window".to_owned()))
        );
    }

    #[test]
    fn rejects_duplicate_widget_ids() {
        let mut editor = EditorState::new(sample_document());
        let parent_id = editor.document().root.id;
        let existing_id = editor.document().root.children[0].id;

        let mut widget = WidgetNode::new("Button");
        widget.id = existing_id;

        let command = EditorCommand::InsertWidget {
            parent_id,
            index: 0,
            widget,
        };

        assert_eq!(
            editor.execute(&command),
            Err(CommandError::DuplicateWidgetId(existing_id))
        );
    }

    #[test]
    fn moves_widget_between_containers() {
        let root = WidgetNode::new("Window")
            .with_child(WidgetNode::new("Container").with_child(WidgetNode::new("Button")))
            .with_child(WidgetNode::new("Container"));

        let mut editor = EditorState::new(UiDocument::new("Move test", root));

        let source_id = editor.document().root.children[0].children[0].id;
        let target_id = editor.document().root.children[1].id;

        let command = EditorCommand::MoveWidget {
            widget_id: source_id,
            new_parent_id: target_id,
            index: 0,
        };

        assert_eq!(editor.execute(&command), Ok(true));
        assert!(editor.document().root.children[0].children.is_empty());
        assert_eq!(editor.document().root.children[1].children[0].id, source_id);
    }

    #[test]
    fn rejects_moving_widget_into_its_descendant() {
        let root = WidgetNode::new("Window")
            .with_child(WidgetNode::new("Container").with_child(WidgetNode::new("Container")));

        let mut editor = EditorState::new(UiDocument::new("Cycle test", root));

        let parent_id = editor.document().root.children[0].id;
        let descendant_id = editor.document().root.children[0].children[0].id;

        let command = EditorCommand::MoveWidget {
            widget_id: parent_id,
            new_parent_id: descendant_id,
            index: 0,
        };

        assert_eq!(
            editor.execute(&command),
            Err(CommandError::MoveIntoDescendant)
        );
    }

    #[test]
    fn failed_move_does_not_modify_document() {
        let root = WidgetNode::new("Window")
            .with_child(WidgetNode::new("Container"))
            .with_child(WidgetNode::new("Container"));

        let mut editor = EditorState::new(UiDocument::new("Atomic move", root));
        let original = editor.document().clone();

        let widget_id = editor.document().root.children[0].id;
        let target_id = editor.document().root.children[1].id;

        let command = EditorCommand::MoveWidget {
            widget_id,
            new_parent_id: target_id,
            index: 99,
        };

        assert!(editor.execute(&command).is_err());
        assert_eq!(editor.document(), &original);
    }

    #[test]
    fn command_changes_can_be_undone_and_redone() {
        let mut editor = EditorState::new(sample_document());
        let root_id = editor.document().root.id;

        let command = EditorCommand::ChangeProperty {
            widget_id: root_id,
            property: "title".to_owned(),
            value: PropertyValue::String("Changed".to_owned()),
        };

        assert_eq!(editor.execute(&command), Ok(true));
        assert!(editor.undo());
        assert!(!editor.document().root.properties.contains_key("title"));

        assert!(editor.redo());
        assert_eq!(
            editor.document().root.properties.get("title"),
            Some(&PropertyValue::String("Changed".to_owned()))
        );
    }
}

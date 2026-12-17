use crate::command::{CommandError, EditorCommand};
use crate::history::History;
use forgeui_model::{UiDocument, WidgetId, WidgetNode};
use forgeui_validation::{DocumentValidator, ValidationReport};
use forgeui_widgets::WidgetRegistry;

/// Central state of an open ForgeUI document.
#[derive(Debug)]
pub struct EditorState {
    document: UiDocument,
    selected_widget: Option<WidgetId>,
    history: History,
}

impl EditorState {
    pub fn new(document: UiDocument) -> Self {
        Self {
            document,
            selected_widget: None,
            history: History::default(),
        }
    }

    /// Validate the current document against a widget registry.
    pub fn validate(&self, registry: &WidgetRegistry) -> ValidationReport {
        DocumentValidator::new(registry).validate(&self.document)
    }

    /// Execute a command only if the resulting document is valid.
    ///
    /// Failed commands do not modify the document or history.
    pub fn execute_validated(
        &mut self,
        command: &EditorCommand,
        registry: &WidgetRegistry,
    ) -> Result<bool, CommandError> {
        let mut candidate = self.document.clone();
        command.execute(&mut candidate)?;
        if candidate == self.document {
            return Ok(false);
        }
        let report = DocumentValidator::new(registry).validate(&candidate);
        if !report.is_valid() {
            return Err(CommandError::ValidationFailed);
        }
        let previous = std::mem::replace(&mut self.document, candidate);
        self.history.record(previous);
        self.refresh_selection();

        Ok(true)
    }

    /// Execute a command and record the change for undo/redo.
    pub fn execute(&mut self, command: &EditorCommand) -> Result<bool, CommandError> {
        let mut updated_document = self.document.clone();
        command.execute(&mut updated_document)?;
        if updated_document == self.document {
            return Ok(false);
        }

        let previous = std::mem::replace(&mut self.document, updated_document);
        self.history.record(previous);
        self.refresh_selection();
        Ok(true)
    }

    pub fn document(&self) -> &UiDocument {
        &self.document
    }

    pub fn selected_widget(&self) -> Option<WidgetId> {
        self.selected_widget
    }

    /// Select a widget if it exists in the document.
    /// Passing None clears the current selection.
    pub fn select_widget(&mut self, id: Option<WidgetId>) -> bool {
        match id {
            None => {
                self.selected_widget = None;
                true
            }
            Some(id) if find_widget(&self.document.root, id).is_some() => {
                self.selected_widget = Some(id);
                true
            }
            Some(_) => false,
        }
    }

    pub fn clear_selection(&mut self) {
        self.selected_widget = None;
    }

    /// Apply a document modification and record it for undo.
    ///
    /// Returns true only when the document actually changes.
    pub fn edit<F>(&mut self, operation: F) -> bool
    where
        F: FnOnce(&mut UiDocument),
    {
        let previous = self.document.clone();

        operation(&mut self.document);

        if self.document == previous {
            return false;
        }

        self.history.record(previous);

        // A selected widget may have been removed by the edit.
        if let Some(id) = self.selected_widget {
            if find_widget(&self.document.root, id).is_none() {
                self.selected_widget = None;
            }
        }

        true
    }

    pub fn undo(&mut self) -> bool {
        let Some(previous) = self.history.undo(&self.document) else {
            return false;
        };

        self.document = previous;
        self.refresh_selection();
        true
    }

    pub fn redo(&mut self) -> bool {
        let Some(next) = self.history.redo(&self.document) else {
            return false;
        };

        self.document = next;
        self.refresh_selection();
        true
    }

    pub fn can_undo(&self) -> bool {
        self.history.can_undo()
    }

    pub fn can_redo(&self) -> bool {
        self.history.can_redo()
    }

    /// Replace the current document and reset the editor state.
    pub fn open_document(&mut self, document: UiDocument) {
        self.document = document;
        self.selected_widget = None;
        self.history.clear();
    }

    fn refresh_selection(&mut self) {
        if let Some(id) = self.selected_widget {
            if find_widget(&self.document.root, id).is_none() {
                self.selected_widget = None;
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

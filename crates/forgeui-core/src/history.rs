use forgeui_model::UiDocument;

/// Snapshot-based undo/redo history.
#[derive(Debug, Default)]
pub(crate) struct History {
    undo_stack: Vec<UiDocument>,
    redo_stack: Vec<UiDocument>,
}

impl History {
    pub fn record(&mut self, previous: UiDocument) {
        self.undo_stack.push(previous);
        self.redo_stack.clear();
    }

    pub fn undo(&mut self, current: &UiDocument) -> Option<UiDocument> {
        let previous = self.undo_stack.pop()?;
        self.redo_stack.push(current.clone());
        Some(previous)
    }

    pub fn redo(&mut self, current: &UiDocument) -> Option<UiDocument> {
        let next = self.redo_stack.pop()?;
        self.undo_stack.push(current.clone());
        Some(next)
    }

    pub fn can_undo(&self) -> bool {
        !self.undo_stack.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo_stack.is_empty()
    }

    pub fn clear(&mut self) {
        self.undo_stack.clear();
        self.redo_stack.clear();
    }
}

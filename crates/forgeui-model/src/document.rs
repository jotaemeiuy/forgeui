use crate::{WidgetId, WidgetNode};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

/// Current UI document format version.
pub const DOCUMENT_VERSION: u32 = 1;

/// A complete interface document.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UiDocument {
    pub version: u32,
    pub name: String,
    pub root: WidgetNode,
}

impl UiDocument {
    pub fn new(name: impl Into<String>, root: WidgetNode) -> Self {
        Self {
            version: DOCUMENT_VERSION,
            name: name.into(),
            root,
        }
    }

    /// Validate document structure and widget identifiers.
    pub fn validate(&self) -> Result<(), ValidationError> {
        if self.version != DOCUMENT_VERSION {
            return Err(ValidationError::UnsupportedVersion(self.version));
        }

        if self.name.trim().is_empty() {
            return Err(ValidationError::EmptyDocumentName);
        }

        let mut ids = HashSet::new();
        self.validate_node(&self.root, &mut ids)
    }

    fn validate_node(
        &self,
        node: &WidgetNode,
        ids: &mut HashSet<WidgetId>,
    ) -> Result<(), ValidationError> {
        if !ids.insert(node.id) {
            return Err(ValidationError::DuplicateWidgetId(node.id));
        }

        if node.widget_type.0.trim().is_empty() {
            return Err(ValidationError::EmptyWidgetType(node.id));
        }

        for child in &node.children {
            self.validate_node(child, ids)?;
        }

        Ok(())
    }

    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }

    pub fn from_json(json: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(json)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ValidationError {
    UnsupportedVersion(u32),
    EmptyDocumentName,
    EmptyWidgetType(WidgetId),
    DuplicateWidgetId(WidgetId),
}

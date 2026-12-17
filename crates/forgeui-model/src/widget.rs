use crate::{Layout, PropertyValue, WidgetId};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Extensible widget type identifier.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct WidgetType(pub String);

impl WidgetType {
    pub fn new(name: impl Into<String>) -> Self {
        Self(name.into())
    }

    pub fn window() -> Self {
        Self::new("Window")
    }

    pub fn container() -> Self {
        Self::new("Container")
    }

    pub fn button() -> Self {
        Self::new("Button")
    }

    pub fn label() -> Self {
        Self::new("Label")
    }
}

/// A node in the UI document hierarchy.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WidgetNode {
    pub id: WidgetId,
    pub widget_type: WidgetType,
    pub properties: BTreeMap<String, PropertyValue>,
    pub layout: Option<Layout>,
    pub children: Vec<WidgetNode>,
}

impl WidgetNode {
    pub fn new(widget_type: impl Into<WidgetType>) -> Self {
        Self {
            id: WidgetId::new(),
            widget_type: widget_type.into(),
            properties: BTreeMap::new(),
            layout: None,
            children: Vec::new(),
        }
    }

    pub fn with_property(
        mut self,
        name: impl Into<String>,
        value: impl Into<PropertyValue>,
    ) -> Self {
        self.properties.insert(name.into(), value.into());
        self
    }

    pub fn with_layout(mut self, layout: Layout) -> Self {
        self.layout = Some(layout);
        self
    }

    pub fn with_child(mut self, child: WidgetNode) -> Self {
        self.children.push(child);
        self
    }

    pub fn add_child(&mut self, child: WidgetNode) {
        self.children.push(child);
    }

    pub fn set_property(&mut self, name: impl Into<String>, value: impl Into<PropertyValue>) {
        self.properties.insert(name.into(), value.into());
    }
}

impl From<String> for WidgetType {
    fn from(value: String) -> Self {
        Self(value)
    }
}

impl From<&str> for WidgetType {
    fn from(value: &str) -> Self {
        Self(value.to_owned())
    }
}

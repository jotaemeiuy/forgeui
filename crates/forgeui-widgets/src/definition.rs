use crate::{PropertyDefinition, WidgetCategory};
use forgeui_model::WidgetType;
use serde::{Deserialize, Serialize};

/// Defines which widget types may be inserted as children.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "policy", content = "types", rename_all = "snake_case")]
pub enum ChildPolicy {
    None,
    Any,
    Only(Vec<WidgetType>),
}

/// Complete metadata definition for a widget type.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WidgetDefinition {
    pub widget_type: WidgetType,
    pub display_name: String,
    pub description: String,
    pub category: WidgetCategory,
    pub properties: Vec<PropertyDefinition>,
    pub child_policy: ChildPolicy,
}

impl WidgetDefinition {
    pub fn new(
        widget_type: WidgetType,
        display_name: impl Into<String>,
        description: impl Into<String>,
        category: WidgetCategory,
        child_policy: ChildPolicy,
    ) -> Self {
        Self {
            widget_type,
            display_name: display_name.into(),
            description: description.into(),
            category,
            properties: Vec::new(),
            child_policy,
        }
    }

    pub fn with_property(mut self, property: PropertyDefinition) -> Self {
        self.properties.push(property);
        self
    }

    pub fn property(&self, name: &str) -> Option<&PropertyDefinition> {
        self.properties
            .iter()
            .find(|property| property.name == name)
    }

    pub fn allows_child(&self, child_type: &WidgetType) -> bool {
        match &self.child_policy {
            ChildPolicy::None => false,
            ChildPolicy::Any => true,
            ChildPolicy::Only(allowed) => allowed.contains(child_type),
        }
    }
}

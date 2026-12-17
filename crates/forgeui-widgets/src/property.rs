use forgeui_model::PropertyValue;
use serde::{Deserialize, Serialize};

/// Describes the expected type of a widget property.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum PropertyKind {
    String,
    Boolean,
    Integer,
    Float,
    Color,
    Dimension,
    Enumeration { options: Vec<String> },
}

/// Metadata describing an editable widget property.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PropertyDefinition {
    pub name: String,
    pub display_name: String,
    pub kind: PropertyKind,
    pub default_value: PropertyValue,
    pub description: String,
}

impl PropertyDefinition {
    pub fn new(
        name: impl Into<String>,
        display_name: impl Into<String>,
        kind: PropertyKind,
        default_value: PropertyValue,
        description: impl Into<String>,
    ) -> Self {
        Self {
            name: name.into(),
            display_name: display_name.into(),
            kind,
            default_value,
            description: description.into(),
        }
    }

    /// Checks whether a value matches the declared property type.
    pub fn accepts(&self, value: &PropertyValue) -> bool {
        match (&self.kind, value) {
            (PropertyKind::String, PropertyValue::String(_)) => true,
            (PropertyKind::Boolean, PropertyValue::Boolean(_)) => true,
            (PropertyKind::Integer, PropertyValue::Integer(_)) => true,
            (PropertyKind::Float, PropertyValue::Float(_)) => true,
            (PropertyKind::Color, PropertyValue::Color(_)) => true,
            (PropertyKind::Dimension, PropertyValue::Dimension(_)) => true,

            (PropertyKind::Enumeration { options }, PropertyValue::Enumeration(value)) => {
                options.contains(value)
            }

            _ => false,
        }
    }
}

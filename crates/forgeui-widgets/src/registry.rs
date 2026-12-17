use crate::{ChildPolicy, PropertyDefinition, PropertyKind, WidgetCategory, WidgetDefinition};
use forgeui_model::{PropertyValue, WidgetType};
use std::collections::BTreeMap;

/// Stores the available widget definitions.
#[derive(Debug, Default)]
pub struct WidgetRegistry {
    definitions: BTreeMap<String, WidgetDefinition>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RegistryError {
    DuplicateWidgetType(String),
}

impl WidgetRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register(&mut self, definition: WidgetDefinition) -> Result<(), RegistryError> {
        let key = definition.widget_type.0.clone();

        if self.definitions.contains_key(&key) {
            return Err(RegistryError::DuplicateWidgetType(key));
        }

        self.definitions.insert(key, definition);

        Ok(())
    }

    pub fn get(&self, widget_type: &WidgetType) -> Option<&WidgetDefinition> {
        self.definitions.get(&widget_type.0)
    }

    pub fn contains(&self, widget_type: &WidgetType) -> bool {
        self.definitions.contains_key(&widget_type.0)
    }

    pub fn iter(&self) -> impl Iterator<Item = &WidgetDefinition> {
        self.definitions.values()
    }

    pub fn len(&self) -> usize {
        self.definitions.len()
    }

    pub fn is_empty(&self) -> bool {
        self.definitions.is_empty()
    }

    /// Creates a registry containing the initial built-in widgets.
    pub fn with_builtins() -> Self {
        let mut registry = Self::new();

        let definitions = [
            WidgetDefinition::new(
                WidgetType::window(),
                "Window",
                "Top-level application window.",
                WidgetCategory::Windows,
                ChildPolicy::Only(vec![WidgetType::container()]),
            )
            .with_property(PropertyDefinition::new(
                "title",
                "Title",
                PropertyKind::String,
                PropertyValue::from("My Application"),
                "Window title.",
            ))
            .with_property(PropertyDefinition::new(
                "width",
                "Width",
                PropertyKind::Dimension,
                PropertyValue::Dimension(1100.0),
                "Initial window width.",
            ))
            .with_property(PropertyDefinition::new(
                "height",
                "Height",
                PropertyKind::Dimension,
                PropertyValue::Dimension(750.0),
                "Initial window height.",
            )),
            WidgetDefinition::new(
                WidgetType::container(),
                "Container",
                "A layout container for child widgets.",
                WidgetCategory::Containers,
                ChildPolicy::Any,
            ),
            WidgetDefinition::new(
                WidgetType::label(),
                "Label",
                "Displays static text.",
                WidgetCategory::Controls,
                ChildPolicy::None,
            )
            .with_property(PropertyDefinition::new(
                "text",
                "Text",
                PropertyKind::String,
                PropertyValue::from("Label"),
                "Text displayed by the label.",
            )),
            WidgetDefinition::new(
                WidgetType::button(),
                "Button",
                "A clickable button.",
                WidgetCategory::Controls,
                ChildPolicy::None,
            )
            .with_property(PropertyDefinition::new(
                "text",
                "Text",
                PropertyKind::String,
                PropertyValue::from("Button"),
                "Text displayed by the button.",
            ))
            .with_property(PropertyDefinition::new(
                "enabled",
                "Enabled",
                PropertyKind::Boolean,
                PropertyValue::Boolean(true),
                "Controls whether the button is enabled.",
            )),
            WidgetDefinition::new(
                WidgetType::new("TextInput"),
                "Text Input",
                "An editable single-line text field.",
                WidgetCategory::Input,
                ChildPolicy::None,
            )
            .with_property(PropertyDefinition::new(
                "placeholder",
                "Placeholder",
                PropertyKind::String,
                PropertyValue::from("Enter text..."),
                "Hint displayed when the field is empty.",
            ))
            .with_property(PropertyDefinition::new(
                "value",
                "Value",
                PropertyKind::String,
                PropertyValue::from(""),
                "Current input value.",
            )),
        ];

        for definition in definitions {
            registry
                .register(definition)
                .expect("built-in widget types must be unique");
        }

        registry
    }
}

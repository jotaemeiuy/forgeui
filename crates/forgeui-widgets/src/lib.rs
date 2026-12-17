mod category;
mod definition;
mod property;
mod registry;

pub use category::WidgetCategory;
pub use definition::{ChildPolicy, WidgetDefinition};
pub use property::{PropertyDefinition, PropertyKind};
pub use registry::{RegistryError, WidgetRegistry};

#[cfg(test)]
mod tests {
    use super::*;
    use forgeui_model::{PropertyValue, WidgetType};

    #[test]
    fn builtins_registry_contains_five_widgets() {
        let registry = WidgetRegistry::with_builtins();

        assert_eq!(registry.len(), 5);
    }

    #[test]
    fn builtins_can_be_resolved() {
        let registry = WidgetRegistry::with_builtins();

        assert!(registry.get(&WidgetType::window()).is_some());
        assert!(registry.get(&WidgetType::container()).is_some());
        assert!(registry.get(&WidgetType::label()).is_some());
        assert!(registry.get(&WidgetType::button()).is_some());
        assert!(registry.get(&WidgetType::new("TextInput")).is_some());
    }

    #[test]
    fn duplicate_widget_registration_is_rejected() {
        let mut registry = WidgetRegistry::with_builtins();

        let duplicate = WidgetDefinition::new(
            WidgetType::button(),
            "Another Button",
            "Duplicate definition.",
            WidgetCategory::Controls,
            ChildPolicy::None,
        );

        assert_eq!(
            registry.register(duplicate),
            Err(RegistryError::DuplicateWidgetType("Button".into()))
        );
    }

    #[test]
    fn property_types_are_validated() {
        let registry = WidgetRegistry::with_builtins();

        let button = registry.get(&WidgetType::button()).unwrap();
        let text = button.property("text").unwrap();
        let enabled = button.property("enabled").unwrap();

        assert!(text.accepts(&PropertyValue::from("Save")));
        assert!(!text.accepts(&PropertyValue::Boolean(true)));

        assert!(enabled.accepts(&PropertyValue::Boolean(false)));
        assert!(!enabled.accepts(&PropertyValue::from("yes")));
    }

    #[test]
    fn default_properties_are_available() {
        let registry = WidgetRegistry::with_builtins();

        let button = registry.get(&WidgetType::button()).unwrap();
        let text = button.property("text").unwrap();

        assert_eq!(text.default_value, PropertyValue::from("Button"));
    }

    #[test]
    fn child_policies_are_enforced() {
        let registry = WidgetRegistry::with_builtins();

        let window = registry.get(&WidgetType::window()).unwrap();
        let button = WidgetType::button();
        let container = WidgetType::container();

        assert!(window.allows_child(&container));
        assert!(!window.allows_child(&button));
    }

    #[test]
    fn controls_do_not_accept_children() {
        let registry = WidgetRegistry::with_builtins();

        let button = registry.get(&WidgetType::button()).unwrap();

        assert!(!button.allows_child(&WidgetType::label()));
    }
}

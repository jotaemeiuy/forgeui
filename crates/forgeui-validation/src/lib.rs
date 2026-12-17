mod diagnostic;
mod validator;

pub use diagnostic::{Diagnostic, Severity, ValidationReport};
pub use validator::DocumentValidator;

#[cfg(test)]
mod tests {
    use super::*;
    use forgeui_model::{PropertyValue, UiDocument, WidgetNode, WidgetType};
    use forgeui_widgets::WidgetRegistry;

    fn registry() -> WidgetRegistry {
        WidgetRegistry::with_builtins()
    }

    fn valid_document() -> UiDocument {
        let button = WidgetNode::new(WidgetType::button())
            .with_property("text", "Save")
            .with_property("enabled", true);

        let label = WidgetNode::new(WidgetType::label()).with_property("text", "Welcome!");

        let container = WidgetNode::new(WidgetType::container())
            .with_child(label)
            .with_child(button);

        let root = WidgetNode::new(WidgetType::window())
            .with_property("title", "My Application")
            .with_child(container);

        UiDocument::new("Main Window", root)
    }

    #[test]
    fn valid_document_has_no_diagnostics() {
        let registry = registry();
        let validator = DocumentValidator::new(&registry);

        let report = validator.validate(&valid_document());

        assert!(report.is_valid());
        assert!(report.is_clean());
        assert_eq!(report.error_count(), 0);
        assert_eq!(report.warning_count(), 0);
    }

    #[test]
    fn invalid_property_type_is_rejected() {
        let registry = registry();
        let validator = DocumentValidator::new(&registry);

        let button = WidgetNode::new(WidgetType::button()).with_property("text", true);

        let root = WidgetNode::new(WidgetType::window())
            .with_child(WidgetNode::new(WidgetType::container()).with_child(button));

        let document = UiDocument::new("Invalid Property", root);
        let report = validator.validate(&document);

        assert!(!report.is_valid());

        assert!(report.diagnostics.iter().any(|diagnostic| {
            diagnostic.code == "property.invalid_type"
                && diagnostic.property.as_deref() == Some("text")
        }));
    }

    #[test]
    fn unknown_widget_type_is_rejected() {
        let registry = registry();
        let validator = DocumentValidator::new(&registry);

        let root = WidgetNode::new(WidgetType::new("UnknownWidget"));
        let document = UiDocument::new("Unknown Widget", root);

        let report = validator.validate(&document);

        assert!(!report.is_valid());

        assert!(
            report
                .diagnostics
                .iter()
                .any(|diagnostic| { diagnostic.code == "widget.unknown_type" })
        );
    }

    #[test]
    fn forbidden_child_relationship_is_rejected() {
        let registry = registry();
        let validator = DocumentValidator::new(&registry);

        let button = WidgetNode::new(WidgetType::button());

        let root = WidgetNode::new(WidgetType::window()).with_child(button);

        let document = UiDocument::new("Invalid Hierarchy", root);
        let report = validator.validate(&document);

        assert!(!report.is_valid());

        assert!(
            report
                .diagnostics
                .iter()
                .any(|diagnostic| { diagnostic.code == "widget.child_not_allowed" })
        );
    }

    #[test]
    fn unknown_property_generates_warning() {
        let registry = registry();
        let validator = DocumentValidator::new(&registry);

        let label = WidgetNode::new(WidgetType::label()).with_property("custom_data", "example");

        let root = WidgetNode::new(WidgetType::window())
            .with_child(WidgetNode::new(WidgetType::container()).with_child(label));

        let document = UiDocument::new("Custom Property", root);
        let report = validator.validate(&document);

        assert!(report.is_valid());
        assert_eq!(report.error_count(), 0);
        assert_eq!(report.warning_count(), 1);
    }

    #[test]
    fn document_with_multiple_errors_reports_all() {
        let registry = registry();
        let validator = DocumentValidator::new(&registry);

        let button = WidgetNode::new(WidgetType::button())
            .with_property("text", PropertyValue::Boolean(false));

        let root = WidgetNode::new(WidgetType::window()).with_child(button);

        let document = UiDocument::new("Multiple Errors", root);
        let report = validator.validate(&document);

        assert!(report.error_count() >= 2);
    }

    #[test]
    fn children_are_validated_even_when_parent_is_unknown() {
        let registry = registry();
        let validator = DocumentValidator::new(&registry);

        let invalid_button = WidgetNode::new(WidgetType::button()).with_property("text", false);

        let root = WidgetNode::new(WidgetType::new("UnknownContainer")).with_child(invalid_button);

        let document = UiDocument::new("Nested Errors", root);
        let report = validator.validate(&document);

        assert!(
            report
                .diagnostics
                .iter()
                .any(|diagnostic| { diagnostic.code == "widget.unknown_type" })
        );

        assert!(
            report
                .diagnostics
                .iter()
                .any(|diagnostic| { diagnostic.code == "property.invalid_type" })
        );
    }
}

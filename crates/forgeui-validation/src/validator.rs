use crate::{Diagnostic, ValidationReport};
use forgeui_model::{UiDocument, ValidationError, WidgetNode};
use forgeui_widgets::WidgetRegistry;

/// Validates UI documents against the registered widget definitions.
pub struct DocumentValidator<'a> {
    registry: &'a WidgetRegistry,
}

impl<'a> DocumentValidator<'a> {
    pub fn new(registry: &'a WidgetRegistry) -> Self {
        Self { registry }
    }

    /// Validates document structure, widget types, properties and hierarchy.
    pub fn validate(&self, document: &UiDocument) -> ValidationReport {
        let mut report = ValidationReport::new();

        self.validate_document_structure(document, &mut report);
        self.validate_node(&document.root, &mut report);

        report
    }

    fn validate_document_structure(&self, document: &UiDocument, report: &mut ValidationReport) {
        if let Err(error) = document.validate() {
            let diagnostic = match error {
                ValidationError::UnsupportedVersion(version) => Diagnostic::error(
                    "document.unsupported_version",
                    format!("Unsupported document version: {version}."),
                    None,
                    None,
                ),
                ValidationError::EmptyDocumentName => Diagnostic::error(
                    "document.empty_name",
                    "The document name cannot be empty.",
                    None,
                    None,
                ),
                ValidationError::EmptyWidgetType(widget_id) => Diagnostic::error(
                    "widget.empty_type",
                    "Widget type cannot be empty.",
                    Some(widget_id),
                    None,
                ),
                ValidationError::DuplicateWidgetId(widget_id) => Diagnostic::error(
                    "widget.duplicate_id",
                    format!("Duplicate widget identifier: {widget_id}."),
                    Some(widget_id),
                    None,
                ),
            };

            report.add(diagnostic);
        }
    }

    fn validate_node(&self, node: &WidgetNode, report: &mut ValidationReport) {
        let Some(definition) = self.registry.get(&node.widget_type) else {
            report.add(Diagnostic::error(
                "widget.unknown_type",
                format!("Widget type '{}' is not registered.", node.widget_type.0),
                Some(node.id),
                None,
            ));

            // Children still need validation, even when their parent is unknown.
            for child in &node.children {
                self.validate_node(child, report);
            }

            return;
        };

        // Validate properties declared by the widget definition.
        for (name, value) in &node.properties {
            match definition.property(name) {
                Some(property_definition) => {
                    if !property_definition.accepts(value) {
                        report.add(Diagnostic::error(
                            "property.invalid_type",
                            format!(
                                "Property '{}' has a value incompatible with its declared type.",
                                name
                            ),
                            Some(node.id),
                            Some(name.clone()),
                        ));
                    }
                }
                None => {
                    report.add(Diagnostic::warning(
                        "property.unknown",
                        format!(
                            "Property '{}' is not declared for widget '{}'.",
                            name, node.widget_type.0
                        ),
                        Some(node.id),
                        Some(name.clone()),
                    ));
                }
            }
        }

        // Validate the parent-child relationship.
        for child in &node.children {
            if !definition.allows_child(&child.widget_type) {
                report.add(Diagnostic::error(
                    "widget.child_not_allowed",
                    format!(
                        "Widget '{}' cannot contain child widget '{}'.",
                        node.widget_type.0, child.widget_type.0
                    ),
                    Some(node.id),
                    None,
                ));
            }

            self.validate_node(child, report);
        }
    }
}

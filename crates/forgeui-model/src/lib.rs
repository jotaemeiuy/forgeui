mod document;
mod id;
mod layout;
mod property;
mod widget;

pub use document::{DOCUMENT_VERSION, UiDocument, ValidationError};
pub use id::WidgetId;
pub use layout::{Alignment, FlexDirection, Justification, Layout};
pub use property::PropertyValue;
pub use widget::{WidgetNode, WidgetType};

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_document() -> UiDocument {
        let button = WidgetNode::new(WidgetType::button())
            .with_property("text", "Save")
            .with_property("enabled", true);

        let label = WidgetNode::new(WidgetType::label()).with_property("text", "Welcome!");

        let container = WidgetNode::new(WidgetType::container())
            .with_layout(Layout::Flex {
                direction: FlexDirection::Column,
                gap: 12.0,
                align: Alignment::Center,
                justify: Justification::Start,
            })
            .with_child(label)
            .with_child(button);

        let root = WidgetNode::new(WidgetType::window())
            .with_property("title", "My Application")
            .with_child(container);

        UiDocument::new("Main Window", root)
    }

    #[test]
    fn document_serializes_and_deserializes() {
        let original = sample_document();

        let json = original.to_json().unwrap();
        let restored = UiDocument::from_json(&json).unwrap();

        assert_eq!(original, restored);
    }

    #[test]
    fn document_validation_succeeds() {
        let document = sample_document();

        assert!(document.validate().is_ok());
    }

    #[test]
    fn empty_document_name_is_rejected() {
        let document = UiDocument::new(" ", WidgetNode::new(WidgetType::window()));

        assert_eq!(document.validate(), Err(ValidationError::EmptyDocumentName));
    }

    #[test]
    fn duplicate_widget_ids_are_rejected() {
        let child = WidgetNode::new(WidgetType::button());

        let mut root = WidgetNode::new(WidgetType::window());
        root.add_child(child.clone());
        root.add_child(child);

        let document = UiDocument::new("Duplicate IDs", root);

        assert!(matches!(
            document.validate(),
            Err(ValidationError::DuplicateWidgetId(_))
        ));
    }
}

use serde::{Deserialize, Serialize};

/// Groups widgets into categories displayed by the editor palette.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WidgetCategory {
    Windows,
    Containers,
    Controls,
    Input,
}

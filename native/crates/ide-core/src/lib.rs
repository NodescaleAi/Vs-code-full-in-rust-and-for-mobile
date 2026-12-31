pub mod workbench;

//! Shared, UI-independent types for the mobile IDE.

/// Stable identifier for an editor tab or document.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct DocumentId(String);

impl DocumentId {
    /// Creates an identifier from a non-empty string.
    pub fn new(value: impl Into<String>) -> Option<Self> {
        let value = value.into();
        (!value.trim().is_empty()).then_some(Self(value))
    }

    /// Returns the identifier as a string slice.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Commands that can be dispatched by menus, shortcuts, or touch controls.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum IdeCommand {
    NewFile,
    OpenFile,
    SaveFile,
    SaveAll,
    Undo,
    Redo,
    Find,
    Replace,
    ToggleExplorer,
    ToggleTerminal,
    ShowSettings,
}

/// Application-wide theme preference.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum ThemePreference {
    #[default]
    System,
    Light,
    Dark,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn document_id_rejects_empty_values() {
        assert!(DocumentId::new("").is_none());
        assert!(DocumentId::new("  ").is_none());
    }

    #[test]
    fn document_id_preserves_value() {
        let id = DocumentId::new("document-1").expect("non-empty id");
        assert_eq!(id.as_str(), "document-1");
    }
}

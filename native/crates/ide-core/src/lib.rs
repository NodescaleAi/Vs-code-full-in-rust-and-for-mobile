// Shared, UI-independent types for the mobile IDE.

pub mod workbench;

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct DocumentId(String);

impl DocumentId {
    pub fn new(value: impl Into<String>) -> Option<Self> {
        let value = value.into();
        (!value.trim().is_empty()).then_some(Self(value))
    }
    pub fn as_str(&self) -> &str { &self.0 }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum IdeCommand {
    NewFile, OpenFile, SaveFile, SaveAll, Undo, Redo, Find, Replace,
    ToggleExplorer, ToggleTerminal, ShowSettings,
}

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

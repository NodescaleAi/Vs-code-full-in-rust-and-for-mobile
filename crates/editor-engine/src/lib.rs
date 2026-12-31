//! UTF-8-safe text editing primitives. UI rendering is deliberately out of scope.

use std::ops::Range;

/// Errors returned by text-buffer edits.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum EditError {
    /// The range is reversed or extends beyond the buffer.
    OutOfBounds,
    /// An endpoint splits a UTF-8 code point.
    InvalidCharBoundary,
}

/// A simple document buffer with snapshot-based undo and redo.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct TextBuffer {
    text: String,
    undo: Vec<String>,
    redo: Vec<String>,
}

impl TextBuffer {
    /// Creates an empty document.
    pub fn new() -> Self {
        Self::default()
    }

    /// Creates a document from UTF-8 text.
    pub fn from_text(text: impl Into<String>) -> Self {
        Self { text: text.into(), undo: Vec::new(), redo: Vec::new() }
    }

    /// Returns the current document text.
    pub fn as_str(&self) -> &str {
        &self.text
    }

    /// Returns the document length in bytes.
    pub fn len_bytes(&self) -> usize {
        self.text.len()
    }

    /// Returns true when the document contains no text.
    pub fn is_empty(&self) -> bool {
        self.text.is_empty()
    }

    /// Replaces a UTF-8 byte range with new text.
    pub fn replace(
        &mut self,
        range: Range<usize>,
        replacement: &str,
    ) -> Result<(), EditError> {
        if range.start > range.end || range.end > self.text.len() {
            return Err(EditError::OutOfBounds);
        }
        if !self.text.is_char_boundary(range.start)
            || !self.text.is_char_boundary(range.end)
        {
            return Err(EditError::InvalidCharBoundary);
        }

        self.undo.push(self.text.clone());
        self.text.replace_range(range, replacement);
        self.redo.clear();
        Ok(())
    }

    /// Restores the previous document snapshot.
    pub fn undo(&mut self) -> bool {
        let Some(previous) = self.undo.pop() else {
            return false;
        };
        self.redo.push(std::mem::replace(&mut self.text, previous));
        true
    }

    /// Reapplies the most recently undone document snapshot.
    pub fn redo(&mut self) -> bool {
        let Some(next) = self.redo.pop() else {
            return false;
        };
        self.undo.push(std::mem::replace(&mut self.text, next));
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replaces_and_undoes_text() {
        let mut buffer = TextBuffer::from_text("hello");
        buffer.replace(0..5, "world").expect("valid range");
        assert_eq!(buffer.as_str(), "world");
        assert!(buffer.undo());
        assert_eq!(buffer.as_str(), "hello");
        assert!(buffer.redo());
        assert_eq!(buffer.as_str(), "world");
    }

    #[test]
    fn rejects_ranges_inside_utf8_code_points() {
        let mut buffer = TextBuffer::from_text("नमस्ते");
        assert_eq!(
            buffer.replace(1..2, "x"),
            Err(EditError::InvalidCharBoundary)
        );
    }

    #[test]
    fn new_edit_clears_redo_history() {
        let mut buffer = TextBuffer::from_text("a");
        buffer.replace(0..1, "b").expect("valid range");
        assert!(buffer.undo());
        buffer.replace(0..1, "c").expect("valid range");
        assert!(!buffer.redo());
        assert_eq!(buffer.as_str(), "c");
    }
}

// UTF-8-safe text editing primitives. UI rendering is deliberately out of scope.

pub mod features;
pub mod session;

use std::ops::Range;

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum EditError {
    OutOfBounds,
    InvalidCharBoundary,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct TextBuffer {
    text: String,
    undo: Vec<String>,
    redo: Vec<String>,
}

impl TextBuffer {
    pub fn new() -> Self { Self::default() }
    pub fn from_text(text: impl Into<String>) -> Self {
        Self { text: text.into(), undo: Vec::new(), redo: Vec::new() }
    }
    pub fn as_str(&self) -> &str { &self.text }
    pub fn len_bytes(&self) -> usize { self.text.len() }
    pub fn is_empty(&self) -> bool { self.text.is_empty() }
    pub fn replace(&mut self, range: Range<usize>, replacement: &str) -> Result<(), EditError> {
        if range.start > range.end || range.end > self.text.len() { return Err(EditError::OutOfBounds); }
        if !self.text.is_char_boundary(range.start) || !self.text.is_char_boundary(range.end) {
            return Err(EditError::InvalidCharBoundary);
        }
        self.undo.push(self.text.clone());
        self.text.replace_range(range, replacement);
        self.redo.clear();
        Ok(())
    }
    pub fn undo(&mut self) -> bool {
        let Some(previous) = self.undo.pop() else { return false; };
        self.redo.push(std::mem::replace(&mut self.text, previous));
        true
    }
    pub fn redo(&mut self) -> bool {
        let Some(next) = self.redo.pop() else { return false; };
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
        assert_eq!(buffer.replace(1..2, "x"), Err(EditError::InvalidCharBoundary));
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

//! Stateful single-cursor editor session built on the UTF-8-safe text buffer.

use crate::{EditError, TextBuffer};
use std::ops::Range;

/// Horizontal or vertical cursor movement direction.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CursorMove {
    Left,
    Right,
    LineStart,
    LineEnd,
    DocumentStart,
    DocumentEnd,
}

/// Selection anchor and active cursor are UTF-8 byte offsets.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Selection {
    pub anchor: usize,
    pub active: usize,
}

impl Selection {
    pub fn range(self) -> Range<usize> {
        self.anchor.min(self.active)..self.anchor.max(self.active)
    }

    pub fn is_empty(self) -> bool {
        self.anchor == self.active
    }
}

/// Editor state shared by desktop and mobile text surfaces.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EditorSession {
    buffer: TextBuffer,
    cursor: usize,
    selection_anchor: Option<usize>,
}

impl EditorSession {
    pub fn new(text: impl Into<String>) -> Self {
        Self { buffer: TextBuffer::from_text(text), cursor: 0, selection_anchor: None }
    }

    pub fn text(&self) -> &str {
        self.buffer.as_str()
    }

    pub fn cursor(&self) -> usize {
        self.cursor
    }

    pub fn selection(&self) -> Option<Selection> {
        self.selection_anchor.map(|anchor| Selection { anchor, active: self.cursor })
            .filter(|selection| !selection.is_empty())
    }

    pub fn is_dirty_since(&self, saved_text: &str) -> bool {
        self.text() != saved_text
    }

    pub fn set_cursor(&mut self, byte_offset: usize) -> bool {
        if byte_offset <= self.text().len() && self.text().is_char_boundary(byte_offset) {
            self.cursor = byte_offset;
            self.selection_anchor = None;
            true
        } else {
            false
        }
    }

    pub fn select_all(&mut self) {
        self.selection_anchor = Some(0);
        self.cursor = self.text().len();
    }

    pub fn clear_selection(&mut self) {
        self.selection_anchor = None;
    }

    pub fn move_cursor(&mut self, movement: CursorMove, extend_selection: bool) {
        let old = self.cursor;
        let text = self.text();
        let next = match movement {
            CursorMove::Left => previous_boundary(text, old),
            CursorMove::Right => next_boundary(text, old),
            CursorMove::DocumentStart => 0,
            CursorMove::DocumentEnd => text.len(),
            CursorMove::LineStart => text[..old].rfind('\n').map_or(0, |index| index + 1),
            CursorMove::LineEnd => text[old..].find('\n').map_or(text.len(), |index| old + index),
        };
        if extend_selection {
            self.selection_anchor.get_or_insert(old);
        } else {
            self.selection_anchor = None;
        }
        self.cursor = next;
    }

    pub fn insert_text(&mut self, inserted: &str) -> Result<(), EditError> {
        let range = self.selection().map_or(self.cursor..self.cursor, Selection::range);
        self.buffer.replace(range.clone(), inserted)?;
        self.cursor = range.start + inserted.len();
        self.selection_anchor = None;
        Ok(())
    }

    pub fn backspace(&mut self) -> Result<bool, EditError> {
        if let Some(selection) = self.selection() {
            self.buffer.replace(selection.range(), "")?;
            self.cursor = selection.range().start;
            self.selection_anchor = None;
            return Ok(true);
        }
        if self.cursor == 0 {
            return Ok(false);
        }
        let start = previous_boundary(self.text(), self.cursor);
        self.buffer.replace(start..self.cursor, "")?;
        self.cursor = start;
        Ok(true)
    }

    pub fn delete_forward(&mut self) -> Result<bool, EditError> {
        if let Some(selection) = self.selection() {
            let range = selection.range();
            self.buffer.replace(range.clone(), "")?;
            self.cursor = range.start;
            self.selection_anchor = None;
            return Ok(true);
        }
        if self.cursor == self.text().len() {
            return Ok(false);
        }
        let end = next_boundary(self.text(), self.cursor);
        self.buffer.replace(self.cursor..end, "")?;
        Ok(true)
    }

    pub fn undo(&mut self) -> bool {
        if !self.buffer.undo() {
            return false;
        }
        self.cursor = self.cursor.min(self.text().len());
        while !self.text().is_char_boundary(self.cursor) {
            self.cursor -= 1;
        }
        self.selection_anchor = None;
        true
    }

    pub fn redo(&mut self) -> bool {
        if !self.buffer.redo() {
            return false;
        }
        self.cursor = self.cursor.min(self.text().len());
        while !self.text().is_char_boundary(self.cursor) {
            self.cursor -= 1;
        }
        self.selection_anchor = None;
        true
    }

    pub fn line_column(&self) -> (usize, usize) {
        let prefix = &self.text()[..self.cursor];
        let line = prefix.bytes().filter(|byte| *byte == b'\n').count();
        let column = prefix.rsplit('\n').next().unwrap_or("").chars().count();
        (line + 1, column + 1)
    }
}

fn previous_boundary(text: &str, offset: usize) -> usize {
    if offset == 0 { return 0; }
    text[..offset].char_indices().next_back().map_or(0, |(index, _)| index)
}

fn next_boundary(text: &str, offset: usize) -> usize {
    if offset >= text.len() { return text.len(); }
    text[offset..].char_indices().nth(1).map_or(text.len(), |(index, _)| offset + index)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inserts_replaces_selection_and_tracks_line_column() {
        let mut editor = EditorSession::new("hello\nworld");
        assert!(editor.set_cursor(5));
        editor.insert_text("!").unwrap();
        assert_eq!(editor.text(), "hello!\nworld");
        assert_eq!(editor.line_column(), (1, 7));
        editor.select_all();
        editor.insert_text("नमस्ते").unwrap();
        assert_eq!(editor.text(), "नमस्ते");
    }

    #[test]
    fn movement_and_backspace_respect_utf8_boundaries() {
        let mut editor = EditorSession::new("aé🙂");
        editor.move_cursor(CursorMove::DocumentEnd, false);
        assert!(editor.backspace().unwrap());
        assert_eq!(editor.text(), "aé");
        assert!(editor.backspace().unwrap());
        assert_eq!(editor.text(), "a");
    }

    #[test]
    fn shift_movement_creates_and_replaces_selection() {
        let mut editor = EditorSession::new("abcd");
        editor.move_cursor(CursorMove::Right, false);
        editor.move_cursor(CursorMove::Right, true);
        assert_eq!(editor.selection().unwrap().range(), 1..2);
        editor.insert_text("XY").unwrap();
        assert_eq!(editor.text(), "aXYcd");
    }

    #[test]
    fn undo_and_redo_restore_text() {
        let mut editor = EditorSession::new("abc");
        editor.set_cursor(3);
        editor.insert_text("d").unwrap();
        assert_eq!(editor.text(), "abcd");
        assert!(editor.undo());
        assert_eq!(editor.text(), "abc");
        assert!(editor.redo());
        assert_eq!(editor.text(), "abcd");
    }

    #[test]
    fn rejects_cursor_inside_multibyte_character() {
        let mut editor = EditorSession::new("é");
        assert!(!editor.set_cursor(1));
        assert!(editor.set_cursor(2));
    }
}

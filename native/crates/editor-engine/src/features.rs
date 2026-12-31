//! Search, replace, and multi-cursor editing primitives shared by editor frontends.

use crate::{EditError, TextBuffer};
use std::ops::Range;

/// Search flags supported by the built-in text search engine.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct SearchOptions {
    pub case_sensitive: bool,
    pub whole_word: bool,
}

/// Finds non-overlapping matches and returns UTF-8 byte ranges.
pub fn find_matches(text: &str, query: &str, options: SearchOptions) -> Vec<Range<usize>> {
    if query.is_empty() {
        return Vec::new();
    }

    let mut matches = Vec::new();
    let mut offset = 0;
    while offset + query.len() <= text.len() {
        if !text.is_char_boundary(offset) {
            offset += 1;
            continue;
        }
        let end = offset + query.len();
        if text.is_char_boundary(end) {
            let candidate = &text[offset..end];
            let equal = if options.case_sensitive {
                candidate == query
            } else {
                candidate.eq_ignore_ascii_case(query)
            };
            if equal && (!options.whole_word || is_word_boundary(text, offset, end)) {
                matches.push(offset..end);
                offset = end;
                continue;
            }
        }
        offset += text[offset..].chars().next().map_or(1, char::len_utf8);
    }
    matches
}

fn is_word_boundary(text: &str, start: usize, end: usize) -> bool {
    let before_is_word = text[..start].chars().next_back().is_some_and(is_word_character);
    let after_is_word = text[end..].chars().next().is_some_and(is_word_character);
    !before_is_word && !after_is_word
}

fn is_word_character(character: char) -> bool {
    character.is_alphanumeric() || character == '_'
}

/// Replaces all matches in a text buffer, from the end to preserve earlier offsets.
pub fn replace_all(
    buffer: &mut TextBuffer,
    query: &str,
    replacement: &str,
    options: SearchOptions,
) -> Result<usize, EditError> {
    let matches = find_matches(buffer.as_str(), query, options);
    for range in matches.iter().rev() {
        buffer.replace(range.clone(), replacement)?;
    }
    Ok(matches.len())
}

/// A validated set of independent insertion cursors.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct MultiCursor {
    offsets: Vec<usize>,
}

impl MultiCursor {
    pub fn new() -> Self {
        Self::default()
    }

    /// Replaces cursor positions, discarding duplicates and rejecting invalid UTF-8 offsets.
    pub fn set_positions(&mut self, text: &str, positions: &[usize]) -> bool {
        if positions.iter().any(|offset| *offset > text.len() || !text.is_char_boundary(*offset)) {
            return false;
        }
        let mut offsets = positions.to_vec();
        offsets.sort_unstable();
        offsets.dedup();
        self.offsets = offsets;
        true
    }

    pub fn positions(&self) -> &[usize] {
        &self.offsets
    }

    /// Inserts the same text at every cursor and returns their updated positions.
    pub fn insert(&mut self, buffer: &mut TextBuffer, inserted: &str) -> Result<(), EditError> {
        let mut updated = Vec::with_capacity(self.offsets.len());
        let mut added_before = 0usize;
        for offset in &self.offsets {
            updated.push(offset + added_before + inserted.len());
            added_before += inserted.len();
        }
        for offset in self.offsets.iter().rev() {
            buffer.replace(*offset..*offset, inserted)?;
        }
        self.offsets = updated;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_case_insensitive_and_whole_word_matches() {
        let text = "Rust rust rustacean";
        let options = SearchOptions { case_sensitive: false, whole_word: true };
        assert_eq!(find_matches(text, "rust", options), vec![0..4, 5..9]);
    }

    #[test]
    fn replace_all_preserves_offsets_and_unicode() {
        let mut buffer = TextBuffer::from_text("नमस्ते world, world");
        let count = replace_all(
            &mut buffer,
            "world",
            "Rust",
            SearchOptions { case_sensitive: true, whole_word: true },
        ).unwrap();
        assert_eq!(count, 2);
        assert_eq!(buffer.as_str(), "नमस्ते Rust, Rust");
    }

    #[test]
    fn multi_cursor_inserts_at_each_utf8_boundary() {
        let mut buffer = TextBuffer::from_text("ab cd");
        let mut cursors = MultiCursor::new();
        assert!(cursors.set_positions(buffer.as_str(), &[0, 3, 0]));
        assert_eq!(cursors.positions(), &[0, 3]);
        cursors.insert(&mut buffer, "X").unwrap();
        assert_eq!(buffer.as_str(), "Xab Xcd");
        assert_eq!(cursors.positions(), &[1, 5]);
    }

    #[test]
    fn multi_cursor_rejects_offsets_inside_code_points() {
        let mut cursors = MultiCursor::new();
        assert!(!cursors.set_positions("é", &[1]));
        assert!(cursors.positions().is_empty());
    }
}

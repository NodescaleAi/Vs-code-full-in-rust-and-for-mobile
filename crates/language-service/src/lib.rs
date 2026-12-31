//! Language tooling data model. LSP transport/client is planned separately.

/// Severity of a language diagnostic.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DiagnosticSeverity {
    Error,
    Warning,
    Information,
    Hint,
}

/// Zero-based line and UTF-16 column range used by common language protocols.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TextPosition {
    pub line: u32,
    pub character: u32,
}

/// A diagnostic reported by a parser, compiler, or language server.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Diagnostic {
    pub start: TextPosition,
    pub end: TextPosition,
    pub severity: DiagnosticSeverity,
    pub message: String,
    pub source: Option<String>,
}

impl Diagnostic {
    /// Creates a diagnostic with a message and source range.
    pub fn new(
        start: TextPosition,
        end: TextPosition,
        severity: DiagnosticSeverity,
        message: impl Into<String>,
    ) -> Self {
        Self { start, end, severity, message: message.into(), source: None }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn diagnostic_keeps_protocol_positions() {
        let start = TextPosition { line: 2, character: 4 };
        let end = TextPosition { line: 2, character: 8 };
        let diagnostic = Diagnostic::new(start, end, DiagnosticSeverity::Error, "unexpected token");
        assert_eq!(diagnostic.start, start);
        assert_eq!(diagnostic.end, end);
        assert_eq!(diagnostic.message, "unexpected token");
    }
}

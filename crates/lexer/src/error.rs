use sena_diagnostics::{Diagnostic, Span};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LexerErrorKind {
    UnexpectedCharacter,
    InvalidOperator,
    UnterminatedString,
    UnterminatedBlockComment,
    InvalidNumber,
    InvalidEscapeSequence,
}

impl LexerErrorKind {
    pub const fn code(&self) -> &'static str {
        match self {
            Self::UnexpectedCharacter => "L001",
            Self::InvalidOperator => "L002",
            Self::UnterminatedString => "L003",
            Self::UnterminatedBlockComment => "L004",
            Self::InvalidNumber => "L005",
            Self::InvalidEscapeSequence => "L006",
        }
    }

    pub const fn message(&self) -> &'static str {
        match self {
            Self::UnexpectedCharacter => "Unexpected character",
            Self::InvalidOperator => "Invalid operator",
            Self::UnterminatedString => "Unterminated string literal",
            Self::UnterminatedBlockComment => "Unterminated block comment",
            Self::InvalidNumber => "Invalid numeric literal",
            Self::InvalidEscapeSequence => "Invalid escape sequence",
        }
    }

    pub const fn help(&self) -> Option<&'static str> {
        match self {
            Self::UnexpectedCharacter => {
                Some("Remove the unexpected character or replace it with a valid token.")
            }
            Self::InvalidOperator => Some("Check whether the operator is supported by SENA."),
            Self::UnterminatedString => Some("Add a closing double quote to terminate the string."),
            Self::UnterminatedBlockComment => {
                Some("Add a closing '*/' to terminate the block comment.")
            }
            Self::InvalidNumber => Some("Check the numeric literal format."),
            Self::InvalidEscapeSequence => {
                Some("Use a supported escape sequence, such as '\\n', '\\t' or '\\\"'.")
            }
        }
    }
}

#[derive(Debug)]
pub struct LexerError {
    pub kind: LexerErrorKind,
    pub diagnostic: Box<Diagnostic>,
}

impl LexerError {
    pub fn new(kind: LexerErrorKind, span: Span) -> Self {
        let mut diagnostic = Diagnostic::error(kind.code(), kind.message(), span);

        if let Some(help) = kind.help() {
            diagnostic = diagnostic.with_help(help);
        }

        Self {
            kind,
            diagnostic: Box::new(diagnostic),
        }
    }
}

impl std::fmt::Display for LexerError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.diagnostic.message)
    }
}

impl std::error::Error for LexerError {}

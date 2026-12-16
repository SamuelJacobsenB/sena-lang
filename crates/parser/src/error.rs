use std::fmt;

use sena_diagnostics::{Diagnostic, Span};
use sena_lexer::TokenKind;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParserErrorKind {
    UnexpectedToken,
    ExpectedToken,
    ExpectedExpression,
    ExpectedType,
    InvalidLiteral,
    UnexpectedEndOfFile,
    InvalidAssignmentTarget,
}

impl ParserErrorKind {
    pub fn code(self) -> &'static str {
        match self {
            Self::UnexpectedToken => "P000",
            Self::ExpectedToken => "P001",
            Self::ExpectedExpression => "P002",
            Self::ExpectedType => "P003",
            Self::InvalidLiteral => "P004",
            Self::UnexpectedEndOfFile => "P005",
            Self::InvalidAssignmentTarget => "P006",
        }
    }

    pub fn message(self) -> &'static str {
        match self {
            Self::UnexpectedToken => "Unexpected token",
            Self::ExpectedToken => "Expected token",
            Self::ExpectedExpression => "Expected expression",
            Self::ExpectedType => "Expected type",
            Self::InvalidLiteral => "Invalid literal",
            Self::UnexpectedEndOfFile => "Unexpected end of file",
            Self::InvalidAssignmentTarget => "Invalid assignment target",
        }
    }
}

#[derive(Debug)]
pub struct ParserError {
    pub kind: ParserErrorKind,
    pub diagnostic: Box<Diagnostic>,
}

impl ParserError {
    fn new(kind: ParserErrorKind, span: Span, message: String) -> Self {
        Self {
            kind,
            diagnostic: Box::new(Diagnostic::error(kind.code(), message, span)),
        }
    }

    pub fn unexpected_token(found: &TokenKind, span: Span) -> Self {
        Self::new(
            ParserErrorKind::UnexpectedToken,
            span,
            format!("Unexpected token: {found:?}"),
        )
    }

    pub fn expected_token(expected: &str, found: &TokenKind, span: Span) -> Self {
        Self::new(
            ParserErrorKind::ExpectedToken,
            span,
            format!("Expected {expected}, found {found:?}"),
        )
    }

    pub fn expected_expression(found: &TokenKind, span: Span) -> Self {
        Self::new(
            ParserErrorKind::ExpectedExpression,
            span,
            format!("Expected expression, found {found:?}"),
        )
    }

    pub fn expected_type(found: &TokenKind, span: Span) -> Self {
        Self::new(
            ParserErrorKind::ExpectedType,
            span,
            format!("Expected type, found {found:?}"),
        )
    }

    pub fn invalid_literal(literal: &str, expected: &str, span: Span) -> Self {
        Self::new(
            ParserErrorKind::InvalidLiteral,
            span,
            format!("Invalid {expected} literal: {literal}"),
        )
    }

    pub fn unexpected_end_of_file(span: Span) -> Self {
        Self::new(
            ParserErrorKind::UnexpectedEndOfFile,
            span,
            "Unexpected end of file".to_string(),
        )
    }

    pub fn invalid_assignment_target(span: Span) -> Self {
        Self::new(
            ParserErrorKind::InvalidAssignmentTarget,
            span,
            "Invalid assignment target".to_string(),
        )
    }
}

impl fmt::Display for ParserError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.diagnostic.message)
    }
}

impl std::error::Error for ParserError {}

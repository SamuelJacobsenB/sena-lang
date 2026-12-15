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
    pub const fn code(&self) -> &'static str {
        match self {
            Self::UnexpectedToken => "P001",
            Self::ExpectedToken => "P002",
            Self::ExpectedExpression => "P003",
            Self::ExpectedType => "P004",
            Self::InvalidLiteral => "P005",
            Self::UnexpectedEndOfFile => "P006",
            Self::InvalidAssignmentTarget => "P007",
        }
    }

    pub const fn message(&self) -> &'static str {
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

    pub const fn help(&self) -> Option<&'static str> {
        match self {
            Self::UnexpectedToken => Some("Check the syntax around this token."),
            Self::ExpectedToken => Some("Add the expected token to complete this statement."),
            Self::ExpectedExpression => Some("Provide a valid expression."),
            Self::ExpectedType => Some("Provide a valid type."),
            Self::InvalidLiteral => Some("Check the literal format."),
            Self::UnexpectedEndOfFile => {
                Some("Complete the statement or expression before the end of the file.")
            }
            Self::InvalidAssignmentTarget => {
                Some("The left-hand side of an assignment must be an assignable expression.")
            }
        }
    }
}

#[derive(Debug)]
pub struct ParserError {
    pub kind: ParserErrorKind,
    pub diagnostic: Diagnostic,
}

impl ParserError {
    fn create(kind: ParserErrorKind, message: impl Into<String>, span: Span) -> Self {
        let mut diagnostic = Diagnostic::error(kind.code(), message, span);

        if let Some(help) = kind.help() {
            diagnostic = diagnostic.with_help(help);
        }

        Self { kind, diagnostic }
    }

    pub fn unexpected_token(found: &TokenKind, span: Span) -> Self {
        Self::create(
            ParserErrorKind::UnexpectedToken,
            format!("Unexpected token '{found:?}'"),
            span,
        )
    }

    pub fn expected_token(expected: &str, found: &TokenKind, span: Span) -> Self {
        Self::create(
            ParserErrorKind::ExpectedToken,
            format!("Expected '{expected}', found '{found:?}'"),
            span,
        )
    }

    pub fn expected_expression(found: &TokenKind, span: Span) -> Self {
        Self::create(
            ParserErrorKind::ExpectedExpression,
            format!("Expected expression, found '{found:?}'"),
            span,
        )
    }

    pub fn expected_type(found: &TokenKind, span: Span) -> Self {
        Self::create(
            ParserErrorKind::ExpectedType,
            format!("Expected type, found '{found:?}'"),
            span,
        )
    }

    pub fn invalid_literal(literal: &str, expected: &str, span: Span) -> Self {
        Self::create(
            ParserErrorKind::InvalidLiteral,
            format!("Invalid {expected} literal '{literal}'"),
            span,
        )
    }

    pub fn unexpected_end_of_file(span: Span) -> Self {
        Self::create(
            ParserErrorKind::UnexpectedEndOfFile,
            "Unexpected end of file",
            span,
        )
    }

    pub fn invalid_assignment_target(span: Span) -> Self {
        Self::create(
            ParserErrorKind::InvalidAssignmentTarget,
            "Invalid assignment target",
            span,
        )
    }
}

impl std::fmt::Display for ParserError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.diagnostic.message)
    }
}

impl std::error::Error for ParserError {}

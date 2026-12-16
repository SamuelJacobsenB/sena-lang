use std::fmt;

use sena_diagnostics::Diagnostic;
use sena_lexer::LexerError;
use sena_parser::ParserError;

#[derive(Debug)]
pub enum CompilerError {
    Diagnostics(Vec<Diagnostic>),
    Internal(String),
}

impl From<Diagnostic> for CompilerError {
    fn from(diagnostic: Diagnostic) -> Self {
        Self::Diagnostics(vec![diagnostic])
    }
}

impl From<LexerError> for CompilerError {
    fn from(error: LexerError) -> Self {
        Self::Diagnostics(vec![*error.diagnostic])
    }
}

impl From<ParserError> for CompilerError {
    fn from(error: ParserError) -> Self {
        Self::Diagnostics(vec![*error.diagnostic])
    }
}

impl fmt::Display for CompilerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Diagnostics(diagnostics) => {
                write!(f, "{} compilation diagnostic(s)", diagnostics.len())
            }
            Self::Internal(message) => write!(f, "Internal compiler error: {message}"),
        }
    }
}

impl std::error::Error for CompilerError {}

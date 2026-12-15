use sena_diagnostics::Span;

use crate::token_kind::TokenKind;

#[derive(Debug)]
pub struct Token<'a> {
    pub kind: TokenKind,
    pub lexeme: &'a str,
    pub span: Span,
}

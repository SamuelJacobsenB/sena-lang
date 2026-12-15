use sena_ast::statement::Statement;
use sena_diagnostics::Span;
use sena_lexer::{Token, TokenKind};

use crate::error::ParserError;

pub struct Parser<'a> {
    idx: usize,
    tokens: &'a [Token<'a>],
}

impl<'a> Parser<'a> {
    pub fn new(tokens: &'a [Token<'a>]) -> Self {
        Self { idx: 0, tokens }
    }

    pub fn peek(&self) -> Option<&Token<'a>> {
        self.tokens.get(self.idx)
    }

    pub fn peek_next(&self) -> Option<&Token<'a>> {
        self.tokens.get(self.idx + 1)
    }

    pub fn peek_span(&self) -> Span {
        if let Some(token) = self.peek() {
            return token.span;
        }

        let position = self.tokens.last().map_or(0, |token| token.span.end);

        Span {
            start: position,
            end: position,
        }
    }

    pub fn advance(&mut self) -> Option<&'a Token<'a>> {
        if self.is_at_end() {
            return None;
        }

        let token = self.tokens.get(self.idx)?;
        self.idx += 1;

        Some(token)
    }

    pub fn is_at_end(&self) -> bool {
        self.peek().is_none_or(|token| token.kind == TokenKind::Eof)
    }

    pub fn check(&self, kind: &TokenKind) -> bool {
        self.peek().is_some_and(|token| &token.kind == kind)
    }

    pub fn match_token(&mut self, kind: &TokenKind) -> bool {
        if self.check(kind) {
            self.advance();
            true
        } else {
            false
        }
    }

    pub fn skip_separators(&mut self) {
        while self.match_token(&TokenKind::Newline) || self.match_token(&TokenKind::Semicolon) {}
    }

    pub fn consume(&mut self, kind: &TokenKind) -> Result<&'a Token<'a>, ParserError> {
        if self.check(kind) {
            return self
                .advance()
                .ok_or_else(|| ParserError::unexpected_end_of_file(self.peek_span()));
        }

        let span = self.peek_span();

        match self.peek() {
            Some(token) => Err(ParserError::expected_token(
                &format!("{kind:?}"),
                &token.kind,
                span,
            )),
            None => Err(ParserError::unexpected_end_of_file(span)),
        }
    }

    pub fn consume_statement_separator(&mut self) -> Result<(), ParserError> {
        if self.match_token(&TokenKind::Semicolon) {
            self.skip_separators();
            return Ok(());
        }

        if self.match_token(&TokenKind::Newline) {
            self.skip_separators();
            return Ok(());
        }

        if self.check(&TokenKind::RightBrace) || self.check(&TokenKind::Eof) {
            return Ok(());
        }

        match self.peek() {
            Some(token) => Err(ParserError::unexpected_token(&token.kind, token.span)),
            None => Err(ParserError::unexpected_end_of_file(self.peek_span())),
        }
    }

    pub fn parse(&mut self) -> Result<Vec<Statement>, ParserError> {
        let mut statements = Vec::new();

        self.skip_separators();

        while !self.is_at_end() {
            statements.push(self.parse_statement()?);
            self.consume_statement_separator()?;
        }

        Ok(statements)
    }
}

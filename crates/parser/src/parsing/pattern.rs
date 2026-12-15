use sena_ast::pattern::Pattern;
use sena_lexer::TokenKind;

use crate::{Parser, error::ParserError};

impl<'a> Parser<'a> {
    pub fn parse_pattern(&mut self) -> Result<Pattern, ParserError> {
        if self.check(&TokenKind::Identifier) {
            let token = self
                .advance()
                .ok_or_else(|| ParserError::unexpected_end_of_file(self.peek_span()))?;

            return Ok(Pattern::Identifier(token.lexeme.to_string()));
        }

        let token = self
            .peek()
            .ok_or_else(|| ParserError::unexpected_end_of_file(self.peek_span()))?;

        Err(ParserError::expected_expression(&token.kind, token.span))
    }
}

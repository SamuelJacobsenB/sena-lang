use sena_ast::{
    declaration::{TraitDeclaration, TraitMethod},
    statement::Statement,
    visibility::Visibility,
};

use sena_lexer::TokenKind;

use crate::{Parser, error::ParserError};

impl<'a> Parser<'a> {
    pub fn parse_trait_declaration(&mut self) -> Result<Statement, ParserError> {
        self.consume(&TokenKind::Trait)?;

        let name = self.consume(&TokenKind::Identifier)?.lexeme.to_string();

        let type_parameters = self.parse_type_parameters()?;

        self.consume(&TokenKind::LeftBrace)?;

        let mut methods = Vec::new();

        self.skip_separators();

        while !self.check(&TokenKind::RightBrace) {
            if self.is_at_end() {
                return Err(ParserError::unexpected_end_of_file(self.peek_span()));
            }

            methods.push(self.parse_trait_method()?);

            self.consume_statement_separator()?;
        }

        self.consume(&TokenKind::RightBrace)?;

        Ok(Statement::TraitDeclaration(TraitDeclaration {
            name,
            type_parameters,
            methods,
            visibility: Visibility::Private,
        }))
    }

    fn parse_trait_method(&mut self) -> Result<TraitMethod, ParserError> {
        let is_async = self.match_token(&TokenKind::Async);

        self.consume(&TokenKind::Function)?;

        let name = self.consume(&TokenKind::Identifier)?.lexeme.to_string();

        let type_parameters = self.parse_type_parameters()?;

        self.consume(&TokenKind::LeftParen)?;

        let mut parameters = Vec::new();

        if !self.check(&TokenKind::RightParen) {
            loop {
                parameters.push(self.parse_parameter()?);

                if !self.match_token(&TokenKind::Comma) {
                    break;
                }

                if self.check(&TokenKind::RightParen) {
                    break;
                }
            }
        }

        self.consume(&TokenKind::RightParen)?;

        let return_type = if self.match_token(&TokenKind::Colon) {
            Some(self.parse_type()?)
        } else {
            None
        };

        Ok(TraitMethod {
            name,
            type_parameters,
            receiver: None,
            parameters,
            return_type,
            is_async,
        })
    }
}

use sena_ast::{
    declaration::{TraitDeclaration, TraitMethod},
    statement::Statement,
    visibility::Visibility,
};

use sena_lexer::TokenKind;

use crate::{Parser, error::ParserError};

impl<'a> Parser<'a> {
    pub(super) fn parse_trait_declaration(&mut self) -> Result<Statement, ParserError> {
        self.consume(&TokenKind::Trait)?;

        let name = self.consume(&TokenKind::Identifier)?.lexeme.to_string();

        self.consume(&TokenKind::LeftBrace)?;

        let mut methods = Vec::new();

        self.skip_separators();

        while !self.check(&TokenKind::RightBrace) {
            self.consume(&TokenKind::Function)?;

            let method_name = self.consume(&TokenKind::Identifier)?.lexeme.to_string();

            self.consume(&TokenKind::LeftParen)?;
            self.consume(&TokenKind::RightParen)?;

            let return_type = if self.match_token(&TokenKind::Colon) {
                Some(self.parse_type()?)
            } else {
                None
            };

            methods.push(TraitMethod {
                name: method_name,
                type_parameters: Vec::new(),
                receiver: None,
                parameters: Vec::new(),
                return_type,
                is_async: false,
            });

            self.consume_statement_separator()?;
        }

        self.consume(&TokenKind::RightBrace)?;

        Ok(Statement::TraitDeclaration(TraitDeclaration {
            name,
            type_parameters: Vec::new(),
            methods,
            visibility: Visibility::Private,
        }))
    }
}

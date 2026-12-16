use sena_ast::{declaration::TypeAliasDeclaration, statement::Statement, visibility::Visibility};
use sena_lexer::TokenKind;

use crate::{Parser, error::ParserError};

impl<'a> Parser<'a> {
    pub fn parse_declaration(&mut self) -> Result<Statement, ParserError> {
        match self.peek().map(|token| token.kind.clone()) {
            Some(TokenKind::Function) | Some(TokenKind::Async) => self.parse_function_declaration(),
            Some(TokenKind::Struct) => self.parse_struct_declaration(),
            Some(TokenKind::Enum) => self.parse_enum_declaration(),
            Some(TokenKind::Trait) => self.parse_trait_declaration(),
            Some(TokenKind::Impl) => self.parse_impl_declaration(),
            Some(TokenKind::Type) => self.parse_type_alias_declaration(),
            _ => {
                let token = self
                    .peek()
                    .ok_or_else(|| ParserError::unexpected_end_of_file(self.peek_span()))?;

                Err(ParserError::unexpected_token(&token.kind, token.span))
            }
        }
    }

    pub fn parse_type_alias_declaration(&mut self) -> Result<Statement, ParserError> {
        self.consume(&TokenKind::Type)?;

        let name = self.consume(&TokenKind::Identifier)?.lexeme.to_string();

        let type_parameters = self.parse_type_parameters()?;

        self.consume(&TokenKind::Equal)?;

        let target = self.parse_type()?;

        Ok(Statement::TypeAlias(TypeAliasDeclaration {
            name,
            type_parameters,
            target,
            visibility: Visibility::Private,
        }))
    }
}

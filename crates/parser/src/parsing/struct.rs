use sena_ast::{
    declaration::{StructDeclaration, StructField},
    statement::Statement,
    visibility::Visibility,
};

use sena_lexer::TokenKind;

use crate::{Parser, error::ParserError};

impl<'a> Parser<'a> {
    pub(super) fn parse_struct_declaration(&mut self) -> Result<Statement, ParserError> {
        self.consume(&TokenKind::Struct)?;

        let name = self.consume(&TokenKind::Identifier)?.lexeme.to_string();

        self.consume(&TokenKind::LeftBrace)?;

        let mut fields = Vec::new();

        self.skip_separators();

        while !self.check(&TokenKind::RightBrace) {
            let field_name = self.consume(&TokenKind::Identifier)?.lexeme.to_string();

            self.consume(&TokenKind::Colon)?;

            let type_annotation = self.parse_type()?;

            let default_value = if self.match_token(&TokenKind::Equal) {
                Some(self.parse_expression()?)
            } else {
                None
            };

            fields.push(StructField {
                name: field_name,
                type_annotation,
                default_value,
                visibility: Visibility::Private,
            });

            self.consume_statement_separator()?;
        }

        self.consume(&TokenKind::RightBrace)?;

        Ok(Statement::StructDeclaration(StructDeclaration {
            name,
            type_parameters: Vec::new(),
            fields,
            visibility: Visibility::Private,
        }))
    }
}

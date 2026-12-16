use sena_ast::{
    declaration::{EnumDeclaration, EnumVariant},
    statement::Statement,
    visibility::Visibility,
};

use sena_lexer::TokenKind;

use crate::{Parser, error::ParserError};

impl<'a> Parser<'a> {
    pub fn parse_enum_declaration(&mut self) -> Result<Statement, ParserError> {
        self.consume(&TokenKind::Enum)?;

        let name = self.consume(&TokenKind::Identifier)?.lexeme.to_string();

        let type_parameters = self.parse_type_parameters()?;

        self.consume(&TokenKind::LeftBrace)?;

        let mut variants = Vec::new();

        self.skip_separators();

        while !self.check(&TokenKind::RightBrace) {
            if self.is_at_end() {
                return Err(ParserError::unexpected_end_of_file(self.peek_span()));
            }

            let variant_name = self.consume(&TokenKind::Identifier)?.lexeme.to_string();

            let mut fields = Vec::new();

            if self.match_token(&TokenKind::LeftParen) {
                if !self.check(&TokenKind::RightParen) {
                    loop {
                        fields.push(self.parse_type()?);

                        if !self.match_token(&TokenKind::Comma) {
                            break;
                        }

                        if self.check(&TokenKind::RightParen) {
                            break;
                        }
                    }
                }

                self.consume(&TokenKind::RightParen)?;
            }

            variants.push(EnumVariant {
                name: variant_name,
                fields,
            });

            if self.match_token(&TokenKind::Comma) {
                self.skip_separators();
            } else {
                self.consume_statement_separator()?;
                self.skip_separators();
            }
        }

        self.consume(&TokenKind::RightBrace)?;

        Ok(Statement::EnumDeclaration(EnumDeclaration {
            name,
            type_parameters,
            variants,
            visibility: Visibility::Private,
        }))
    }
}

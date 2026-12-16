use sena_ast::{declaration::ImplDeclaration, statement::Statement};

use sena_lexer::TokenKind;

use crate::{Parser, error::ParserError};

impl<'a> Parser<'a> {
    pub fn parse_impl_declaration(&mut self) -> Result<Statement, ParserError> {
        self.consume(&TokenKind::Impl)?;

        let type_parameters = self.parse_type_parameters()?;

        let first_type = self.parse_type()?;

        let (trait_type, target_type) = if self.match_token(&TokenKind::For) {
            let target_type = self.parse_type()?;
            (Some(first_type), target_type)
        } else {
            (None, first_type)
        };

        self.consume(&TokenKind::LeftBrace)?;

        let mut methods = Vec::new();

        self.skip_separators();

        while !self.check(&TokenKind::RightBrace) {
            if self.is_at_end() {
                return Err(ParserError::unexpected_end_of_file(self.peek_span()));
            }

            match self.parse_function_declaration()? {
                Statement::FunctionDeclaration(function) => {
                    methods.push(function);
                }
                _ => unreachable!(),
            }

            self.consume_statement_separator()?;
        }

        self.consume(&TokenKind::RightBrace)?;

        Ok(Statement::ImplDeclaration(ImplDeclaration {
            type_parameters,
            trait_type,
            target_type,
            methods,
        }))
    }
}

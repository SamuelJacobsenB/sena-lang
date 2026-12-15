use sena_ast::{declaration::ImplDeclaration, statement::Statement};

use sena_lexer::TokenKind;

use crate::{Parser, error::ParserError};

impl<'a> Parser<'a> {
    pub fn parse_impl_declaration(&mut self) -> Result<Statement, ParserError> {
        self.consume(&TokenKind::Impl)?;

        let target_type = self.parse_type()?;

        self.consume(&TokenKind::LeftBrace)?;

        let mut methods = Vec::new();

        self.skip_separators();

        while !self.check(&TokenKind::RightBrace) {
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
            type_parameters: Vec::new(),
            trait_type: None,
            target_type,
            methods,
        }))
    }
}

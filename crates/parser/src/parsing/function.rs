use sena_ast::{
    declaration::FunctionDeclaration,
    function::{Parameter, TypeParameter},
    statement::Statement,
};

use sena_lexer::TokenKind;

use crate::{Parser, error::ParserError};

impl<'a> Parser<'a> {
    pub(super) fn parse_function_declaration(&mut self) -> Result<Statement, ParserError> {
        self.consume(&TokenKind::Function)?;

        let name = self.consume(&TokenKind::Identifier)?.lexeme.to_string();

        let type_parameters: Vec<TypeParameter> = Vec::new();

        self.consume(&TokenKind::LeftParen)?;

        let parameters: Vec<Parameter> = Vec::new();

        self.consume(&TokenKind::RightParen)?;

        let return_type = if self.match_token(&TokenKind::Colon) {
            Some(self.parse_type()?)
        } else {
            None
        };

        let body = self.parse_block()?;

        let declaration = FunctionDeclaration {
            name,
            type_parameters,
            receiver: None,
            parameters,
            return_type,
            body,
            is_async: false,
            visibility: sena_ast::visibility::Visibility::Private,
        };

        Ok(Statement::FunctionDeclaration(declaration))
    }
}

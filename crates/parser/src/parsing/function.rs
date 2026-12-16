use sena_ast::{
    declaration::FunctionDeclaration,
    function::{Parameter, TypeParameter},
    statement::Statement,
    types::Type,
    visibility::Visibility,
};

use sena_lexer::TokenKind;

use crate::{Parser, error::ParserError};

impl<'a> Parser<'a> {
    pub fn parse_function_declaration(&mut self) -> Result<Statement, ParserError> {
        let is_async = self.match_token(&TokenKind::Async);

        self.consume(&TokenKind::Function)?;

        let name = self.consume(&TokenKind::Identifier)?.lexeme.to_string();

        let type_parameters = self.parse_type_parameters()?;

        self.consume(&TokenKind::LeftParen)?;

        let parameters = self.parse_parameters()?;

        self.consume(&TokenKind::RightParen)?;

        let return_type = if self.match_token(&TokenKind::Colon) {
            Some(self.parse_type()?)
        } else {
            None
        };

        let body = self.parse_block()?;

        Ok(Statement::FunctionDeclaration(FunctionDeclaration {
            name,
            type_parameters,
            receiver: None,
            parameters,
            return_type,
            body,
            is_async,
            visibility: Visibility::Private,
        }))
    }

    pub fn parse_type_parameters(&mut self) -> Result<Vec<TypeParameter>, ParserError> {
        if !self.match_token(&TokenKind::LessThan) {
            return Ok(Vec::new());
        }

        let mut parameters = Vec::new();

        loop {
            let name = self.consume(&TokenKind::Identifier)?.lexeme.to_string();

            let constraints = if self.match_token(&TokenKind::Colon) {
                self.parse_type_constraints()?
            } else {
                Vec::new()
            };

            parameters.push(TypeParameter { name, constraints });

            if !self.match_token(&TokenKind::Comma) {
                break;
            }

            if self.check(&TokenKind::GreaterThan) {
                break;
            }
        }

        self.consume(&TokenKind::GreaterThan)?;

        Ok(parameters)
    }

    fn parse_type_constraints(&mut self) -> Result<Vec<Type>, ParserError> {
        let mut constraints = Vec::new();

        loop {
            constraints.push(self.parse_type()?);

            if !self.match_token(&TokenKind::Plus) {
                break;
            }
        }

        Ok(constraints)
    }

    fn parse_parameters(&mut self) -> Result<Vec<Parameter>, ParserError> {
        let mut parameters = Vec::new();

        if self.check(&TokenKind::RightParen) {
            return Ok(parameters);
        }

        loop {
            parameters.push(self.parse_parameter()?);

            if !self.match_token(&TokenKind::Comma) {
                break;
            }

            if self.check(&TokenKind::RightParen) {
                break;
            }
        }

        Ok(parameters)
    }

    pub fn parse_parameter(&mut self) -> Result<Parameter, ParserError> {
        let name = self.consume(&TokenKind::Identifier)?.lexeme.to_string();

        self.consume(&TokenKind::Colon)?;

        let type_annotation = self.parse_type()?;

        Ok(Parameter {
            name,
            type_annotation,
        })
    }
}

use sena_ast::expression::{
    ArrayExpression, BlockExpression, CallExpression, Expression, Identifier, IfElseBranch,
    IfExpression, IndexExpression, Literal, LoopExpression, MemberExpression,
};

use sena_lexer::TokenKind;

use crate::{Parser, error::ParserError};

impl<'a> Parser<'a> {
    pub(super) fn parse_postfix(&mut self) -> Result<Expression, ParserError> {
        let mut expression = self.parse_primary()?;

        loop {
            if self.match_token(&TokenKind::LeftParen) {
                expression = self.finish_call(expression)?;
            } else if self.match_token(&TokenKind::Dot) {
                let property = self.consume(&TokenKind::Identifier)?.lexeme.to_string();

                expression = Expression::Member(MemberExpression {
                    object: Box::new(expression),
                    property,
                });
            } else if self.match_token(&TokenKind::LeftBracket) {
                let index = self.parse_expression()?;

                self.consume(&TokenKind::RightBracket)?;

                expression = Expression::Index(IndexExpression {
                    object: Box::new(expression),
                    index: Box::new(index),
                });
            } else {
                break;
            }
        }

        Ok(expression)
    }

    fn finish_call(&mut self, callee: Expression) -> Result<Expression, ParserError> {
        let mut arguments = Vec::new();

        if !self.check(&TokenKind::RightParen) {
            loop {
                arguments.push(self.parse_expression()?);

                if !self.match_token(&TokenKind::Comma) {
                    break;
                }

                if self.check(&TokenKind::RightParen) {
                    break;
                }
            }
        }

        self.consume(&TokenKind::RightParen)?;

        Ok(Expression::Call(CallExpression {
            callee: Box::new(callee),
            arguments,
        }))
    }

    pub(super) fn parse_primary(&mut self) -> Result<Expression, ParserError> {
        if self.match_token(&TokenKind::True) {
            return Ok(Expression::Literal(Literal::Boolean(true)));
        }

        if self.match_token(&TokenKind::False) {
            return Ok(Expression::Literal(Literal::Boolean(false)));
        }

        if self.match_token(&TokenKind::Null) {
            return Ok(Expression::Literal(Literal::Null));
        }

        if self.check(&TokenKind::Integer) {
            let token = self
                .advance()
                .ok_or_else(|| ParserError::unexpected_end_of_file(self.peek_span()))?;

            let value = token
                .lexeme
                .parse::<i128>()
                .map_err(|_| ParserError::invalid_literal(token.lexeme, "integer", token.span))?;

            return Ok(Expression::Literal(Literal::Integer(value)));
        }

        if self.check(&TokenKind::Float) {
            let token = self
                .advance()
                .ok_or_else(|| ParserError::unexpected_end_of_file(self.peek_span()))?;

            let value = token
                .lexeme
                .parse::<f64>()
                .ok()
                .filter(|value| value.is_finite())
                .ok_or_else(|| ParserError::invalid_literal(token.lexeme, "float", token.span))?;

            return Ok(Expression::Literal(Literal::Float(value)));
        }

        if self.check(&TokenKind::String) {
            let token = self
                .advance()
                .ok_or_else(|| ParserError::unexpected_end_of_file(self.peek_span()))?;

            let value = token
                .lexeme
                .get(1..token.lexeme.len().saturating_sub(1))
                .ok_or_else(|| ParserError::invalid_literal(token.lexeme, "string", token.span))?
                .to_string();

            return Ok(Expression::Literal(Literal::String(value)));
        }

        if self.match_token(&TokenKind::LeftParen) {
            let expression = self.parse_expression()?;
            self.consume(&TokenKind::RightParen)?;
            return Ok(expression);
        }

        if self.match_token(&TokenKind::LeftBracket) {
            return self.parse_array_expression();
        }

        if self.check(&TokenKind::If) {
            return self.parse_if_expression();
        }

        if self.check(&TokenKind::Loop) {
            return self.parse_loop_expression();
        }

        if self.check(&TokenKind::Identifier) {
            return self.parse_identifier_expression();
        }

        if self.check(&TokenKind::Identifier) {
            return self.parse_identifier_expression();
        }

        match self.peek() {
            Some(token) if token.kind == TokenKind::Eof => {
                Err(ParserError::unexpected_end_of_file(token.span))
            }
            Some(token) => Err(ParserError::expected_expression(&token.kind, token.span)),
            None => Err(ParserError::unexpected_end_of_file(self.peek_span())),
        }
    }

    fn parse_identifier_expression(&mut self) -> Result<Expression, ParserError> {
        let token = self.consume(&TokenKind::Identifier)?;

        Ok(Expression::Identifier(Identifier {
            name: token.lexeme.to_string(),
        }))
    }

    fn parse_array_expression(&mut self) -> Result<Expression, ParserError> {
        let mut elements = Vec::new();

        if !self.check(&TokenKind::RightBracket) {
            loop {
                elements.push(self.parse_expression()?);

                if !self.match_token(&TokenKind::Comma) {
                    break;
                }

                if self.check(&TokenKind::RightBracket) {
                    break;
                }
            }
        }

        self.consume(&TokenKind::RightBracket)?;

        Ok(Expression::Array(ArrayExpression { elements }))
    }

    pub(super) fn parse_if_expression(&mut self) -> Result<Expression, ParserError> {
        self.consume(&TokenKind::If)?;

        let condition = Box::new(self.parse_expression()?);
        let then_branch = self.parse_block_expression()?;

        let else_branch = if self.match_token(&TokenKind::Else) {
            if self.check(&TokenKind::If) {
                match self.parse_if_expression()? {
                    Expression::If(expression) => Some(IfElseBranch::If(Box::new(expression))),
                    _ => unreachable!(),
                }
            } else {
                Some(IfElseBranch::Block(self.parse_block_expression()?))
            }
        } else {
            None
        };

        Ok(Expression::If(IfExpression {
            condition,
            then_branch,
            else_branch,
        }))
    }

    pub(super) fn parse_loop_expression(&mut self) -> Result<Expression, ParserError> {
        self.consume(&TokenKind::Loop)?;

        let body = self.parse_block_expression()?;

        Ok(Expression::Loop(LoopExpression { body }))
    }

    fn parse_block_expression(&mut self) -> Result<BlockExpression, ParserError> {
        self.consume(&TokenKind::LeftBrace)?;

        let mut statements = Vec::new();

        self.skip_separators();

        while !self.check(&TokenKind::RightBrace) {
            if self.is_at_end() {
                return Err(ParserError::unexpected_end_of_file(self.peek_span()));
            }

            statements.push(self.parse_statement()?);
            self.consume_statement_separator()?;
        }

        self.consume(&TokenKind::RightBrace)?;

        Ok(BlockExpression {
            statements,
            value: None,
        })
    }
}

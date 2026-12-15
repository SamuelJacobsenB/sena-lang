use crate::{error::ParserError, parser::Parser};

use sena_ast::expression::{
    AssignmentExpression, BinaryExpression, BinaryOperator, CallExpression, Expression, Identifier,
    Literal, UnaryExpression, UnaryOperator,
};

use sena_lexer::TokenKind;

impl<'a> Parser<'a> {
    pub(super) fn parse_expression(&mut self) -> Result<Expression, ParserError> {
        self.parse_assignment()
    }

    fn parse_assignment(&mut self) -> Result<Expression, ParserError> {
        let expression = self.parse_logical_or()?;

        if self.match_token(TokenKind::Equal) {
            let value = self.parse_assignment()?;

            return Ok(Expression::Assignment(AssignmentExpression {
                target: Box::new(expression),
                value: Box::new(value),
            }));
        }

        Ok(expression)
    }

    fn parse_logical_or(&mut self) -> Result<Expression, ParserError> {
        let mut expression = self.parse_logical_and()?;

        while self.match_token(TokenKind::Or) {
            let right = self.parse_logical_and()?;
            expression = self.binary(expression, BinaryOperator::Or, right);
        }

        Ok(expression)
    }

    fn parse_logical_and(&mut self) -> Result<Expression, ParserError> {
        let mut expression = self.parse_equality()?;

        while self.match_token(TokenKind::And) {
            let right = self.parse_equality()?;
            expression = self.binary(expression, BinaryOperator::And, right);
        }

        Ok(expression)
    }

    fn parse_equality(&mut self) -> Result<Expression, ParserError> {
        let mut expression = self.parse_comparison()?;

        loop {
            let operator = if self.match_token(TokenKind::EqualEqual) {
                BinaryOperator::Equal
            } else if self.match_token(TokenKind::NotEqual) {
                BinaryOperator::NotEqual
            } else {
                break;
            };

            let right = self.parse_comparison()?;
            expression = self.binary(expression, operator, right);
        }

        Ok(expression)
    }

    fn parse_comparison(&mut self) -> Result<Expression, ParserError> {
        let mut expression = self.parse_term()?;

        loop {
            let operator = if self.match_token(TokenKind::LessThan) {
                BinaryOperator::LessThan
            } else if self.match_token(TokenKind::GreaterThan) {
                BinaryOperator::GreaterThan
            } else if self.match_token(TokenKind::LessThanOrEqual) {
                BinaryOperator::LessThanOrEqual
            } else if self.match_token(TokenKind::GreaterThanOrEqual) {
                BinaryOperator::GreaterThanOrEqual
            } else {
                break;
            };

            let right = self.parse_term()?;
            expression = self.binary(expression, operator, right);
        }

        Ok(expression)
    }

    fn parse_term(&mut self) -> Result<Expression, ParserError> {
        let mut expression = self.parse_factor()?;

        loop {
            let operator = if self.match_token(TokenKind::Plus) {
                BinaryOperator::Add
            } else if self.match_token(TokenKind::Minus) {
                BinaryOperator::Subtract
            } else {
                break;
            };

            let right = self.parse_factor()?;
            expression = self.binary(expression, operator, right);
        }

        Ok(expression)
    }

    fn parse_factor(&mut self) -> Result<Expression, ParserError> {
        let mut expression = self.parse_unary()?;

        loop {
            let operator = if self.match_token(TokenKind::Star) {
                BinaryOperator::Multiply
            } else if self.match_token(TokenKind::Slash) {
                BinaryOperator::Divide
            } else if self.match_token(TokenKind::Percent) {
                BinaryOperator::Modulo
            } else {
                break;
            };

            let right = self.parse_unary()?;
            expression = self.binary(expression, operator, right);
        }

        Ok(expression)
    }

    fn parse_unary(&mut self) -> Result<Expression, ParserError> {
        let operator = if self.match_token(TokenKind::Minus) {
            Some(UnaryOperator::Negate)
        } else if self.match_token(TokenKind::Not) {
            Some(UnaryOperator::Not)
        } else {
            None
        };

        if let Some(operator) = operator {
            let operand = self.parse_unary()?;

            return Ok(Expression::Unary(UnaryExpression {
                operator,
                operand: Box::new(operand),
            }));
        }

        self.parse_call()
    }

    fn parse_call(&mut self) -> Result<Expression, ParserError> {
        let mut expression = self.parse_primary()?;

        while self.match_token(TokenKind::LeftParen) {
            let mut arguments = Vec::new();

            if !self.check(TokenKind::RightParen) {
                loop {
                    arguments.push(self.parse_expression()?);

                    if !self.match_token(TokenKind::Comma) {
                        break;
                    }
                }
            }

            self.consume(TokenKind::RightParen)?;

            expression = Expression::Call(CallExpression {
                callee: Box::new(expression),
                arguments,
            });
        }

        Ok(expression)
    }

    fn parse_primary(&mut self) -> Result<Expression, ParserError> {
        if self.match_token(TokenKind::True) {
            return Ok(Expression::Literal(Literal::Boolean(true)));
        }

        if self.match_token(TokenKind::False) {
            return Ok(Expression::Literal(Literal::Boolean(false)));
        }

        if self.match_token(TokenKind::Null) {
            return Ok(Expression::Literal(Literal::Null));
        }

        if self.check(TokenKind::Integer) {
            let token = match self.advance() {
                Some(token) => token,
                None => {
                    return Err(ParserError::unexpected_end_of_file(self.peek_span()));
                }
            };

            let value = match token.lexeme.parse::<i64>() {
                Ok(value) => value,
                Err(_) => {
                    return Err(ParserError::invalid_literal(
                        token.lexeme,
                        "integer",
                        token.span,
                    ));
                }
            };

            return Ok(Expression::Literal(Literal::Integer(value)));
        }

        if self.check(TokenKind::Float) {
            let token = match self.advance() {
                Some(token) => token,
                None => {
                    return Err(ParserError::unexpected_end_of_file(self.peek_span()));
                }
            };

            let value = match token.lexeme.parse::<f64>() {
                Ok(value) if value.is_finite() => value,
                _ => {
                    return Err(ParserError::invalid_literal(
                        token.lexeme,
                        "float",
                        token.span,
                    ));
                }
            };

            return Ok(Expression::Literal(Literal::Float(value)));
        }

        if self.check(TokenKind::String) {
            let token = match self.advance() {
                Some(token) => token,
                None => {
                    return Err(ParserError::unexpected_end_of_file(self.peek_span()));
                }
            };

            let value = match token.lexeme.get(1..token.lexeme.len().saturating_sub(1)) {
                Some(value) => value.to_string(),
                None => {
                    return Err(ParserError::invalid_literal(
                        token.lexeme,
                        "string",
                        token.span,
                    ));
                }
            };

            return Ok(Expression::Literal(Literal::String(value)));
        }

        if self.check(TokenKind::Identifier) {
            let token = match self.advance() {
                Some(token) => token,
                None => {
                    return Err(ParserError::unexpected_end_of_file(self.peek_span()));
                }
            };

            return Ok(Expression::Identifier(Identifier {
                name: token.lexeme.to_string(),
            }));
        }

        if self.match_token(TokenKind::LeftParen) {
            let expression = self.parse_expression()?;

            self.consume(TokenKind::RightParen)?;

            return Ok(expression);
        }

        match self.peek() {
            Some(token) if token.kind == TokenKind::Eof => {
                Err(ParserError::unexpected_end_of_file(token.span))
            }

            Some(token) => Err(ParserError::expected_expression(&token.kind, token.span)),

            None => Err(ParserError::unexpected_end_of_file(self.peek_span())),
        }
    }

    fn binary(&self, left: Expression, operator: BinaryOperator, right: Expression) -> Expression {
        Expression::Binary(BinaryExpression {
            left: Box::new(left),
            operator,
            right: Box::new(right),
        })
    }
}

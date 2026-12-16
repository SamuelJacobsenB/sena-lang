use sena_ast::expression::{
    AssignmentExpression, AssignmentOperator, BinaryExpression, BinaryOperator, Expression,
    UnaryExpression, UnaryOperator,
};

use sena_lexer::TokenKind;

use crate::{Parser, error::ParserError};

impl<'a> Parser<'a> {
    pub(super) fn parse_expression(&mut self) -> Result<Expression, ParserError> {
        self.parse_assignment()
    }

    fn parse_assignment(&mut self) -> Result<Expression, ParserError> {
        let target = self.parse_range()?;

        let operator = if self.match_token(&TokenKind::Equal) {
            Some(AssignmentOperator::Assign)
        } else if self.match_token(&TokenKind::PlusEqual) {
            Some(AssignmentOperator::Add)
        } else if self.match_token(&TokenKind::MinusEqual) {
            Some(AssignmentOperator::Subtract)
        } else if self.match_token(&TokenKind::StarEqual) {
            Some(AssignmentOperator::Multiply)
        } else if self.match_token(&TokenKind::SlashEqual) {
            Some(AssignmentOperator::Divide)
        } else if self.match_token(&TokenKind::PercentEqual) {
            Some(AssignmentOperator::Modulo)
        } else {
            None
        };

        let Some(operator) = operator else {
            return Ok(target);
        };

        if !matches!(
            target,
            Expression::Identifier(_) | Expression::Member(_) | Expression::Index(_)
        ) {
            return Err(ParserError::invalid_assignment_target(self.peek_span()));
        }

        let value = self.parse_assignment()?;

        Ok(Expression::Assignment(AssignmentExpression {
            target: Box::new(target),
            operator,
            value: Box::new(value),
        }))
    }

    fn parse_range(&mut self) -> Result<Expression, ParserError> {
        let start = self.parse_logical_or()?;

        let inclusive = if self.match_token(&TokenKind::RangeInclusive) {
            true
        } else if self.match_token(&TokenKind::Range) {
            false
        } else {
            return Ok(start);
        };

        let end = self.parse_logical_or()?;

        Ok(Expression::Range(sena_ast::expression::RangeExpression {
            start: Some(Box::new(start)),
            end: Some(Box::new(end)),
            inclusive,
        }))
    }

    fn parse_logical_or(&mut self) -> Result<Expression, ParserError> {
        let mut expression = self.parse_logical_and()?;

        while self.match_token(&TokenKind::Or) {
            let right = self.parse_logical_and()?;
            expression = self.binary(expression, BinaryOperator::Or, right);
        }

        Ok(expression)
    }

    fn parse_logical_and(&mut self) -> Result<Expression, ParserError> {
        let mut expression = self.parse_equality()?;

        while self.match_token(&TokenKind::And) {
            let right = self.parse_equality()?;
            expression = self.binary(expression, BinaryOperator::And, right);
        }

        Ok(expression)
    }

    fn parse_equality(&mut self) -> Result<Expression, ParserError> {
        let mut expression = self.parse_comparison()?;

        loop {
            let operator = if self.match_token(&TokenKind::EqualEqual) {
                BinaryOperator::Equal
            } else if self.match_token(&TokenKind::NotEqual) {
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
            let operator = if self.match_token(&TokenKind::LessThan) {
                BinaryOperator::LessThan
            } else if self.match_token(&TokenKind::GreaterThan) {
                BinaryOperator::GreaterThan
            } else if self.match_token(&TokenKind::LessThanOrEqual) {
                BinaryOperator::LessThanOrEqual
            } else if self.match_token(&TokenKind::GreaterThanOrEqual) {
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
            let operator = if self.match_token(&TokenKind::Plus) {
                BinaryOperator::Add
            } else if self.match_token(&TokenKind::Minus) {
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
            let operator = if self.match_token(&TokenKind::Star) {
                BinaryOperator::Multiply
            } else if self.match_token(&TokenKind::Slash) {
                BinaryOperator::Divide
            } else if self.match_token(&TokenKind::Percent) {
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
        if self.match_token(&TokenKind::Minus) {
            let operand = self.parse_unary()?;

            return Ok(Expression::Unary(UnaryExpression {
                operator: UnaryOperator::Negate,
                operand: Box::new(operand),
            }));
        }

        if self.match_token(&TokenKind::Not) {
            let operand = self.parse_unary()?;

            return Ok(Expression::Unary(UnaryExpression {
                operator: UnaryOperator::Not,
                operand: Box::new(operand),
            }));
        }

        if self.match_token(&TokenKind::Await) {
            let expression = self.parse_unary()?;

            return Ok(Expression::Await(Box::new(expression)));
        }

        self.parse_postfix()
    }

    fn binary(&self, left: Expression, operator: BinaryOperator, right: Expression) -> Expression {
        Expression::Binary(BinaryExpression {
            left: Box::new(left),
            operator,
            right: Box::new(right),
        })
    }
}

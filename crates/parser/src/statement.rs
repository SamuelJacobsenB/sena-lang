use sena_ast::statement::{
    BlockStatement, FailStatement, ForStatement, IfStatement, LoopStatement, ReturnStatement,
    Statement, VariableDeclaration, VariableKind, WhileStatement,
};
use sena_lexer::TokenKind;

use crate::{Parser, error::ParserError};

impl<'a> Parser<'a> {
    pub(super) fn parse_statement(&mut self) -> Result<Statement, ParserError> {
        let token = match self.peek() {
            Some(token) => token,
            None => {
                return Err(ParserError::unexpected_end_of_file(self.peek_span()));
            }
        };

        match token.kind.clone() {
            TokenKind::Var | TokenKind::Let | TokenKind::Const => self.parse_variable_declaration(),

            TokenKind::LeftBrace => self.parse_block().map(Statement::Block),

            TokenKind::If => self.parse_if_statement(),
            TokenKind::While => self.parse_while_statement(),
            TokenKind::For => self.parse_for_statement(),
            TokenKind::Loop => self.parse_loop_statement(),
            TokenKind::Return => self.parse_return_statement(),
            TokenKind::Fail => self.parse_fail_statement(),

            TokenKind::Break => {
                self.advance();
                Ok(Statement::Break)
            }

            TokenKind::Continue => {
                self.advance();
                Ok(Statement::Continue)
            }

            _ => self.parse_expression_statement(),
        }
    }

    pub fn parse_variable_declaration(&mut self) -> Result<Statement, ParserError> {
        let token = match self.advance() {
            Some(token) => token,
            None => {
                return Err(ParserError::unexpected_end_of_file(self.peek_span()));
            }
        };

        let kind = match token.kind {
            TokenKind::Let => VariableKind::Let,
            TokenKind::Var => VariableKind::Var,
            TokenKind::Const => VariableKind::Const,

            _ => {
                return Err(ParserError::unexpected_token(&token.kind, token.span));
            }
        };

        let name = self.consume(TokenKind::Identifier)?.lexeme.to_string();

        let type_annotation = if self.match_token(TokenKind::Colon) {
            Some(self.parse_type()?)
        } else {
            None
        };

        let initializer = if self.match_token(TokenKind::Equal) {
            Some(self.parse_expression()?)
        } else {
            None
        };

        Ok(Statement::VariableDeclaration(VariableDeclaration {
            kind,
            name,
            type_annotation,
            initializer,
        }))
    }

    pub(super) fn parse_expression_statement(&mut self) -> Result<Statement, ParserError> {
        let expression = self.parse_expression()?;

        Ok(Statement::Expression(expression))
    }

    pub(super) fn parse_block(&mut self) -> Result<BlockStatement, ParserError> {
        self.consume(TokenKind::LeftBrace)?;

        let mut statements = Vec::new();

        self.skip_separators();

        while !self.check(TokenKind::RightBrace) {
            if self.is_at_end() {
                return Err(ParserError::unexpected_end_of_file(self.peek_span()));
            }

            statements.push(self.parse_statement()?);
            self.consume_statement_separator()?;
        }

        self.consume(TokenKind::RightBrace)?;

        Ok(BlockStatement { statements })
    }

    pub(super) fn parse_if_statement(&mut self) -> Result<Statement, ParserError> {
        self.consume(TokenKind::If)?;

        let condition = self.parse_expression()?;
        let then_branch = Box::new(self.parse_statement()?);

        let previous_idx = self.idx;

        while self.match_token(TokenKind::Newline) {}

        let else_branch = if self.match_token(TokenKind::Else) {
            Some(Box::new(self.parse_statement()?))
        } else {
            self.idx = previous_idx;
            None
        };

        Ok(Statement::If(IfStatement {
            condition,
            then_branch,
            else_branch,
        }))
    }

    pub(super) fn parse_while_statement(&mut self) -> Result<Statement, ParserError> {
        self.consume(TokenKind::While)?;

        let condition = self.parse_expression()?;
        let body = Box::new(self.parse_statement()?);

        Ok(Statement::While(WhileStatement { condition, body }))
    }

    pub(super) fn parse_for_statement(&mut self) -> Result<Statement, ParserError> {
        self.consume(TokenKind::For)?;

        let variable = self.consume(TokenKind::Identifier)?.lexeme.to_string();

        self.consume(TokenKind::In)?;

        let iterable = self.parse_expression()?;
        let body = Box::new(self.parse_statement()?);

        Ok(Statement::For(ForStatement {
            variable,
            iterable,
            body,
        }))
    }

    pub(super) fn parse_loop_statement(&mut self) -> Result<Statement, ParserError> {
        self.consume(TokenKind::Loop)?;

        let body = self.parse_block()?;

        Ok(Statement::Loop(LoopStatement { body }))
    }

    pub(super) fn parse_return_statement(&mut self) -> Result<Statement, ParserError> {
        self.consume(TokenKind::Return)?;

        let value = if self.check(TokenKind::RightBrace)
            || self.check(TokenKind::Newline)
            || self.check(TokenKind::Semicolon)
            || self.check(TokenKind::Eof)
            || self.peek().is_none()
        {
            None
        } else {
            Some(self.parse_expression()?)
        };

        Ok(Statement::Return(ReturnStatement { value }))
    }

    pub(super) fn parse_fail_statement(&mut self) -> Result<Statement, ParserError> {
        self.consume(TokenKind::Fail)?;

        let value = self.parse_expression()?;

        Ok(Statement::Fail(FailStatement { value }))
    }
}

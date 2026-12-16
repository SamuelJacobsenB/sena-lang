use sena_ast::statement::{
    BlockStatement, BreakStatement, FailStatement, ForStatement, ReturnStatement, Statement,
    VariableDeclaration, VariableKind, WhileStatement,
};

use sena_lexer::TokenKind;

use crate::{Parser, error::ParserError};

impl<'a> Parser<'a> {
    pub(crate) fn parse_statement(&mut self) -> Result<Statement, ParserError> {
        let token = match self.peek() {
            Some(token) => token,
            None => {
                return Err(ParserError::unexpected_end_of_file(self.peek_span()));
            }
        };

        match token.kind.clone() {
            TokenKind::Var | TokenKind::Let | TokenKind::Const => self.parse_variable_declaration(),

            TokenKind::Function | TokenKind::Async => self.parse_function_declaration(),

            TokenKind::Struct => self.parse_struct_declaration(),
            TokenKind::Trait => self.parse_trait_declaration(),
            TokenKind::Impl => self.parse_impl_declaration(),
            TokenKind::Enum => self.parse_enum_declaration(),
            TokenKind::Type => self.parse_type_alias_declaration(),

            TokenKind::Module => self.parse_module_declaration(),
            TokenKind::Import => self.parse_import_declaration(),

            TokenKind::LeftBrace => self.parse_block().map(Statement::Block),

            TokenKind::While => self.parse_while_statement(),
            TokenKind::For => self.parse_for_statement(),

            TokenKind::Return => self.parse_return_statement(),
            TokenKind::Fail => self.parse_fail_statement(),
            TokenKind::Break => self.parse_break_statement(),

            TokenKind::Continue => {
                self.advance();
                Ok(Statement::Continue)
            }

            _ => self.parse_expression_statement(),
        }
    }

    fn parse_variable_declaration(&mut self) -> Result<Statement, ParserError> {
        let token = self
            .advance()
            .ok_or_else(|| ParserError::unexpected_end_of_file(self.peek_span()))?;

        let kind = match &token.kind {
            TokenKind::Let => VariableKind::Let,
            TokenKind::Var => VariableKind::Var,
            TokenKind::Const => VariableKind::Const,
            _ => {
                return Err(ParserError::unexpected_token(&token.kind, token.span));
            }
        };

        let name = self.consume(&TokenKind::Identifier)?.lexeme.to_string();

        let type_annotation = if self.match_token(&TokenKind::Colon) {
            Some(self.parse_type()?)
        } else {
            None
        };

        let initializer = if self.match_token(&TokenKind::Equal) {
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

    fn parse_expression_statement(&mut self) -> Result<Statement, ParserError> {
        let expression = self.parse_expression()?;
        Ok(Statement::Expression(expression))
    }

    pub fn parse_block(&mut self) -> Result<BlockStatement, ParserError> {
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

        Ok(BlockStatement { statements })
    }

    pub fn parse_while_statement(&mut self) -> Result<Statement, ParserError> {
        self.consume(&TokenKind::While)?;

        let condition = self.parse_expression()?;
        let body = Box::new(self.parse_statement()?);

        Ok(Statement::While(WhileStatement { condition, body }))
    }

    fn parse_for_statement(&mut self) -> Result<Statement, ParserError> {
        self.consume(&TokenKind::For)?;

        let variable = self.consume(&TokenKind::Identifier)?.lexeme.to_string();

        self.consume(&TokenKind::In)?;

        let iterable = self.parse_expression()?;
        let body = Box::new(self.parse_statement()?);

        Ok(Statement::For(ForStatement {
            variable,
            iterable,
            body,
        }))
    }

    fn parse_return_statement(&mut self) -> Result<Statement, ParserError> {
        self.consume(&TokenKind::Return)?;

        let value = if self.check(&TokenKind::RightBrace)
            || self.check(&TokenKind::Newline)
            || self.check(&TokenKind::Semicolon)
            || self.check(&TokenKind::Eof)
            || self.peek().is_none()
        {
            None
        } else {
            Some(self.parse_expression()?)
        };

        Ok(Statement::Return(ReturnStatement { value }))
    }

    fn parse_fail_statement(&mut self) -> Result<Statement, ParserError> {
        self.consume(&TokenKind::Fail)?;

        let value = self.parse_expression()?;

        Ok(Statement::Fail(FailStatement { value }))
    }

    fn parse_break_statement(&mut self) -> Result<Statement, ParserError> {
        self.consume(&TokenKind::Break)?;

        let value = if self.check(&TokenKind::RightBrace)
            || self.check(&TokenKind::Newline)
            || self.check(&TokenKind::Semicolon)
            || self.check(&TokenKind::Eof)
            || self.peek().is_none()
        {
            None
        } else {
            Some(self.parse_expression()?)
        };

        Ok(Statement::Break(BreakStatement { value }))
    }
}

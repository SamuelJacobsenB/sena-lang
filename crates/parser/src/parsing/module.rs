use sena_ast::statement::{ImportDeclaration, ImportItem, ModuleDeclaration, Statement};
use sena_lexer::TokenKind;

use crate::{Parser, error::ParserError};

impl<'a> Parser<'a> {
    pub fn parse_module_declaration(&mut self) -> Result<Statement, ParserError> {
        self.consume(&TokenKind::Module)?;

        let path = self.parse_module_path()?;

        Ok(Statement::Module(ModuleDeclaration { path }))
    }

    pub fn parse_import_declaration(&mut self) -> Result<Statement, ParserError> {
        self.consume(&TokenKind::Import)?;

        let is_selective = self.peek_next().is_some_and(|token| {
            matches!(
                token.kind,
                TokenKind::From | TokenKind::As | TokenKind::Comma
            )
        });

        let (path, items) = if is_selective {
            let items = self.parse_import_items()?;

            self.consume(&TokenKind::From)?;

            let path = self.parse_module_path()?;

            (path, items)
        } else {
            let path = self.parse_module_path()?;

            (path, Vec::new())
        };

        Ok(Statement::Import(ImportDeclaration { path, items }))
    }

    fn parse_import_items(&mut self) -> Result<Vec<ImportItem>, ParserError> {
        let mut items = Vec::new();

        loop {
            let name = self.consume(&TokenKind::Identifier)?.lexeme.to_string();

            let alias = if self.match_token(&TokenKind::As) {
                Some(self.consume(&TokenKind::Identifier)?.lexeme.to_string())
            } else {
                None
            };

            items.push(ImportItem { name, alias });

            if !self.match_token(&TokenKind::Comma) {
                break;
            }
        }

        Ok(items)
    }

    pub(super) fn parse_module_path(&mut self) -> Result<Vec<String>, ParserError> {
        let mut path = Vec::new();

        let first = self.consume(&TokenKind::Identifier)?.lexeme.to_string();

        path.push(first);

        while self.match_token(&TokenKind::Dot) {
            let segment = self.consume(&TokenKind::Identifier)?.lexeme.to_string();

            path.push(segment);
        }

        Ok(path)
    }
}

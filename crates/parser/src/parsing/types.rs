use sena_ast::types::{GenericType, NamedType, PrimitiveType, Type, UnionType};

use sena_lexer::TokenKind;

use crate::{Parser, error::ParserError};

impl<'a> Parser<'a> {
    pub fn parse_type(&mut self) -> Result<Type, ParserError> {
        self.parse_union_type()
    }

    fn parse_union_type(&mut self) -> Result<Type, ParserError> {
        let mut types = vec![self.parse_optional_type()?];

        while self.match_token(&TokenKind::Pipe) {
            types.push(self.parse_optional_type()?);
        }

        if types.len() == 1 {
            Ok(types.remove(0))
        } else {
            Ok(Type::Union(UnionType { types }))
        }
    }

    fn parse_optional_type(&mut self) -> Result<Type, ParserError> {
        let mut type_ = self.parse_primary_type()?;

        if self.match_token(&TokenKind::Question) {
            if self.check(&TokenKind::Question) {
                let token = self
                    .peek()
                    .ok_or_else(|| ParserError::unexpected_end_of_file(self.peek_span()))?;

                return Err(ParserError::expected_type(&token.kind, token.span));
            }

            type_ = Type::Optional(Box::new(type_));
        }

        Ok(type_)
    }

    fn parse_primary_type(&mut self) -> Result<Type, ParserError> {
        let token = self.consume(&TokenKind::Identifier)?;
        let mut name = token.lexeme.to_string();

        while self.match_token(&TokenKind::Dot) {
            let segment = self.consume(&TokenKind::Identifier)?;
            name.push('.');
            name.push_str(segment.lexeme);
        }

        let primitive = match name.as_str() {
            "i8" => Some(PrimitiveType::I8),
            "i16" => Some(PrimitiveType::I16),
            "i32" | "int" => Some(PrimitiveType::I32),
            "i64" | "long" => Some(PrimitiveType::I64),
            "i128" => Some(PrimitiveType::I128),

            "u8" | "byte" => Some(PrimitiveType::U8),
            "u16" => Some(PrimitiveType::U16),
            "u32" | "uint" => Some(PrimitiveType::U32),
            "u64" | "ulong" => Some(PrimitiveType::U64),
            "u128" => Some(PrimitiveType::U128),

            "f32" | "float" => Some(PrimitiveType::F32),
            "f64" | "double" => Some(PrimitiveType::F64),

            "isize" => Some(PrimitiveType::Isize),
            "usize" => Some(PrimitiveType::Usize),

            "bool" => Some(PrimitiveType::Bool),
            "char" => Some(PrimitiveType::Char),
            "string" => Some(PrimitiveType::String),
            "unit" => Some(PrimitiveType::Unit),
            "never" => Some(PrimitiveType::Never),

            _ => None,
        };

        if let Some(primitive) = primitive {
            return Ok(Type::Primitive(primitive));
        }

        if self.match_token(&TokenKind::LessThan) {
            return self.parse_generic_type(&name);
        }

        Ok(Type::Named(NamedType { name }))
    }

    fn parse_generic_type(&mut self, name: &str) -> Result<Type, ParserError> {
        let mut arguments = Vec::new();

        if self.check(&TokenKind::GreaterThan) {
            let token = self.peek().unwrap();

            return Err(ParserError::expected_type(&token.kind, token.span));
        }

        loop {
            arguments.push(self.parse_type()?);

            if !self.match_token(&TokenKind::Comma) {
                break;
            }

            if self.check(&TokenKind::GreaterThan) {
                break;
            }
        }

        self.consume(&TokenKind::GreaterThan)?;

        Ok(Type::Generic(GenericType {
            name: name.to_string(),
            arguments,
        }))
    }
}

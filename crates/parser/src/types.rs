use sena_ast::types::{GenericType, NamedType, PrimitiveType, Type, UnionType};

use sena_lexer::TokenKind;

use crate::{Parser, error::ParserError};

impl<'a> Parser<'a> {
    pub(super) fn parse_type(&mut self) -> Result<Type, ParserError> {
        self.parse_union_type()
    }

    fn parse_union_type(&mut self) -> Result<Type, ParserError> {
        let mut types = vec![self.parse_optional_type()?];

        while self.match_token(TokenKind::Pipe) {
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

        if self.match_token(TokenKind::Question) {
            type_ = Type::Optional(Box::new(type_));
        }

        Ok(type_)
    }

    fn parse_primary_type(&mut self) -> Result<Type, ParserError> {
        let token = self.consume(TokenKind::Identifier)?;

        let name = token.lexeme;

        let primitive = match name {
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

        if self.check(TokenKind::LessThan) {
            return self.parse_generic_type(name);
        }

        Ok(Type::Named(NamedType {
            name: name.to_string(),
        }))
    }

    fn parse_generic_type(&mut self, name: &str) -> Result<Type, ParserError> {
        self.consume(TokenKind::LessThan)?;

        let mut arguments = Vec::new();

        arguments.push(self.parse_type()?);

        while self.match_token(TokenKind::Comma) {
            arguments.push(self.parse_type()?);
        }

        self.consume(TokenKind::GreaterThan)?;

        Ok(Type::Generic(GenericType {
            name: name.to_string(),
            arguments,
        }))
    }
}

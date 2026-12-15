use crate::{
    expression::Expression,
    function::{Parameter, Receiver, TypeParameter},
    statement::BlockStatement,
    types::Type,
    visibility::Visibility,
};

#[derive(Debug, Clone, PartialEq)]
pub struct FunctionDeclaration {
    pub name: String,
    pub type_parameters: Vec<TypeParameter>,
    pub receiver: Option<Receiver>,
    pub parameters: Vec<Parameter>,
    pub return_type: Option<Type>,
    pub body: BlockStatement,
    pub is_async: bool,
    pub visibility: Visibility,
}

#[derive(Debug, Clone, PartialEq)]
pub struct StructDeclaration {
    pub name: String,
    pub type_parameters: Vec<TypeParameter>,
    pub fields: Vec<StructField>,
    pub visibility: Visibility,
}

#[derive(Debug, Clone, PartialEq)]
pub struct StructField {
    pub name: String,
    pub type_annotation: Type,
    pub default_value: Option<Expression>,
    pub visibility: Visibility,
}

#[derive(Debug, Clone, PartialEq)]
pub struct EnumDeclaration {
    pub name: String,
    pub type_parameters: Vec<TypeParameter>,
    pub variants: Vec<EnumVariant>,
    pub visibility: Visibility,
}

#[derive(Debug, Clone, PartialEq)]
pub struct EnumVariant {
    pub name: String,
    pub fields: Vec<Type>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TraitDeclaration {
    pub name: String,
    pub type_parameters: Vec<TypeParameter>,
    pub methods: Vec<TraitMethod>,
    pub visibility: Visibility,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TraitMethod {
    pub name: String,
    pub type_parameters: Vec<TypeParameter>,
    pub receiver: Option<Receiver>,
    pub parameters: Vec<Parameter>,
    pub return_type: Option<Type>,
    pub is_async: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ImplDeclaration {
    pub type_parameters: Vec<TypeParameter>,
    pub trait_type: Option<Type>,
    pub target_type: Type,
    pub methods: Vec<FunctionDeclaration>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TypeAliasDeclaration {
    pub name: String,
    pub type_parameters: Vec<TypeParameter>,
    pub target: Type,
    pub visibility: Visibility,
}

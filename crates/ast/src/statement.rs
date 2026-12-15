use crate::{
    declaration::{
        EnumDeclaration, FunctionDeclaration, ImplDeclaration, StructDeclaration, TraitDeclaration,
        TypeAliasDeclaration,
    },
    expression::Expression,
    types::Type,
};

#[derive(Debug, Clone, PartialEq)]
pub enum Statement {
    VariableDeclaration(VariableDeclaration),

    FunctionDeclaration(FunctionDeclaration),
    StructDeclaration(StructDeclaration),
    EnumDeclaration(EnumDeclaration),
    TraitDeclaration(TraitDeclaration),
    ImplDeclaration(ImplDeclaration),
    TypeAlias(TypeAliasDeclaration),

    Block(BlockStatement),

    While(WhileStatement),
    For(ForStatement),

    Return(ReturnStatement),
    Fail(FailStatement),
    Break(BreakStatement),
    Continue,

    Module(ModuleDeclaration),
    Import(ImportDeclaration),

    Expression(Expression),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VariableKind {
    Let,
    Var,
    Const,
}

#[derive(Debug, Clone, PartialEq)]
pub struct VariableDeclaration {
    pub kind: VariableKind,
    pub name: String,
    pub type_annotation: Option<Type>,
    pub initializer: Option<Expression>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct BlockStatement {
    pub statements: Vec<Statement>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct WhileStatement {
    pub condition: Expression,
    pub body: Box<Statement>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ForStatement {
    pub variable: String,
    pub iterable: Expression,
    pub body: Box<Statement>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ReturnStatement {
    pub value: Option<Expression>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FailStatement {
    pub value: Expression,
}

#[derive(Debug, Clone, PartialEq)]
pub struct BreakStatement {
    pub value: Option<Expression>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ModuleDeclaration {
    pub path: Vec<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ImportDeclaration {
    pub path: Vec<String>,
    pub items: Vec<ImportItem>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ImportItem {
    pub name: String,
    pub alias: Option<String>,
}

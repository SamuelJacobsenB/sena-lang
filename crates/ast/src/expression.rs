use crate::{
    function::{Parameter, TypeParameter},
    pattern::Pattern,
    statement::Statement,
    types::Type,
};

#[derive(Debug, Clone, PartialEq)]
pub enum Expression {
    Literal(Literal),
    Identifier(Identifier),

    Binary(BinaryExpression),
    Unary(UnaryExpression),
    Assignment(AssignmentExpression),

    Call(CallExpression),
    Member(MemberExpression),
    Index(IndexExpression),

    Array(ArrayExpression),
    Tuple(TupleExpression),
    Struct(StructExpression),

    Range(RangeExpression),

    If(IfExpression),
    Match(MatchExpression),
    Loop(LoopExpression),

    Function(FunctionExpression),

    Await(Box<Expression>),
}

#[derive(Debug, Clone, PartialEq)]
pub enum Literal {
    Integer(i128),
    Float(f64),
    String(String),
    Character(char),
    Boolean(bool),
    Null,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Identifier {
    pub name: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct BinaryExpression {
    pub left: Box<Expression>,
    pub operator: BinaryOperator,
    pub right: Box<Expression>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinaryOperator {
    Add,
    Subtract,
    Multiply,
    Divide,
    Modulo,

    Equal,
    NotEqual,

    LessThan,
    GreaterThan,
    LessThanOrEqual,
    GreaterThanOrEqual,

    And,
    Or,
}

#[derive(Debug, Clone, PartialEq)]
pub struct UnaryExpression {
    pub operator: UnaryOperator,
    pub operand: Box<Expression>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnaryOperator {
    Negate,
    Not,
}

#[derive(Debug, Clone, PartialEq)]
pub struct AssignmentExpression {
    pub target: Box<Expression>,
    pub operator: AssignmentOperator,
    pub value: Box<Expression>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AssignmentOperator {
    Assign,
    Add,
    Subtract,
    Multiply,
    Divide,
    Modulo,
}

#[derive(Debug, Clone, PartialEq)]
pub struct CallExpression {
    pub callee: Box<Expression>,
    pub arguments: Vec<Expression>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MemberExpression {
    pub object: Box<Expression>,
    pub property: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct IndexExpression {
    pub object: Box<Expression>,
    pub index: Box<Expression>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ArrayExpression {
    pub elements: Vec<Expression>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TupleExpression {
    pub elements: Vec<Expression>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct StructExpression {
    pub name: String,
    pub fields: Vec<StructFieldInitializer>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct StructFieldInitializer {
    pub name: String,
    pub value: Expression,
}

#[derive(Debug, Clone, PartialEq)]
pub struct RangeExpression {
    pub start: Option<Box<Expression>>,
    pub end: Option<Box<Expression>>,
    pub inclusive: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct IfExpression {
    pub condition: Box<Expression>,
    pub then_branch: BlockExpression,
    pub else_branch: Option<IfElseBranch>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum IfElseBranch {
    Block(BlockExpression),
    If(Box<IfExpression>),
}

#[derive(Debug, Clone, PartialEq)]
pub struct MatchExpression {
    pub expression: Box<Expression>,
    pub arms: Vec<MatchExpressionArm>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MatchExpressionArm {
    pub pattern: Pattern,
    pub value: Expression,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LoopExpression {
    pub body: BlockExpression,
}

#[derive(Debug, Clone, PartialEq)]
pub struct BlockExpression {
    pub statements: Vec<Statement>,
    pub value: Option<Box<Expression>>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FunctionExpression {
    pub parameters: Vec<Parameter>,
    pub type_parameters: Vec<TypeParameter>,
    pub return_type: Option<Type>,
    pub body: FunctionBody,
    pub is_async: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub enum FunctionBody {
    Block(BlockExpression),
    Expression(Box<Expression>),
}

use crate::expression::Literal;

#[derive(Debug, Clone, PartialEq)]
pub enum Pattern {
    Wildcard,
    Literal(Literal),
    Identifier(String),
    Variant(VariantPattern),
    Tuple(TuplePattern),
    Array(ArrayPattern),
    Range(RangePattern),
    Or(Vec<Pattern>),
}

#[derive(Debug, Clone, PartialEq)]
pub struct VariantPattern {
    pub name: String,
    pub fields: Vec<Pattern>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TuplePattern {
    pub elements: Vec<Pattern>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ArrayPattern {
    pub elements: Vec<Pattern>,
    pub rest: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct RangePattern {
    pub start: Literal,
    pub end: Literal,
    pub inclusive: bool,
}

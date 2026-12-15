#[derive(Debug, Clone, PartialEq)]
pub enum Type {
    Primitive(PrimitiveType),
    Named(NamedType),
    Optional(Box<Type>),
    Union(UnionType),
    Generic(GenericType),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PrimitiveType {
    I8,
    I16,
    I32,
    I64,
    I128,

    U8,
    U16,
    U32,
    U64,
    U128,

    F32,
    F64,

    Isize,
    Usize,

    Bool,
    Char,
    String,

    Unit,
    Never,
}

#[derive(Debug, Clone, PartialEq)]
pub struct NamedType {
    pub name: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct UnionType {
    pub types: Vec<Type>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct GenericType {
    pub name: String,
    pub arguments: Vec<Type>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Type {
    Primitive(PrimitiveType),

    Named(NamedType),
    Generic(GenericType),

    Optional(Box<Type>),
    Union(UnionType),
    Tuple(Vec<Type>),

    Array { element: Box<Type>, size: usize },
    List(Box<Type>),
    Slice { element: Box<Type> },

    Reference { inner: Box<Type>, mutable: bool },

    Function(FunctionType),

    Infer,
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
pub struct GenericType {
    pub name: String,
    pub arguments: Vec<Type>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct UnionType {
    pub types: Vec<Type>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FunctionType {
    pub parameters: Vec<Type>,
    pub return_type: Box<Type>,
    pub is_async: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TokenKind {
    Identifier,
    Integer,
    Float,
    String,
    True,
    False,
    Null,

    Let,
    Var,
    Const,

    Function,
    Return,
    Async,
    Await,

    If,
    Else,
    Match,
    While,
    For,
    In,
    Loop,
    Break,
    Continue,

    Struct,
    Enum,
    Trait,
    Impl,
    Type,
    SelfValue,

    Module,
    Import,
    Public,

    Fail,

    Plus,
    Minus,
    Star,
    Slash,
    Percent,

    Equal,
    EqualEqual,
    NotEqual,

    LessThan,
    GreaterThan,
    LessThanOrEqual,
    GreaterThanOrEqual,

    And,
    Or,
    Not,

    Arrow,
    Question,
    Pipe,

    LeftParen,
    RightParen,
    LeftBrace,
    RightBrace,
    LeftBracket,
    RightBracket,

    Colon,
    Comma,
    Dot,
    Semicolon,

    Range,
    RangeInclusive,

    Newline,
    Eof,
}

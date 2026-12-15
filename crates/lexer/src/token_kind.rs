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
    From,
    As,

    Fail,

    Plus,
    Minus,
    Star,
    Slash,
    Percent,

    Equal,
    EqualEqual,
    NotEqual,

    PlusEqual,
    MinusEqual,
    StarEqual,
    SlashEqual,
    PercentEqual,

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

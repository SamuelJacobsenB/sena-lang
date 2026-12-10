use crate::{lexer::Lexer, token_kind::TokenKind};

fn assert_tokens(source: &str, expected: &[(TokenKind, &str)]) {
    let tokens = Lexer::new(source).tokenize().unwrap();

    assert_eq!(tokens.len(), expected.len() + 1);

    for (token, (kind, lexeme)) in tokens.iter().zip(expected) {
        assert_eq!(&token.kind, kind);
        assert_eq!(token.lexeme, *lexeme);
    }

    assert_eq!(tokens.last().unwrap().kind, TokenKind::Eof);
}

#[test]
fn identifiers_and_keywords() {
    assert_tokens(
        "let user_name = true; function get_value() { return null }",
        &[
            (TokenKind::Let, "let"),
            (TokenKind::Identifier, "user_name"),
            (TokenKind::Equal, "="),
            (TokenKind::True, "true"),
            (TokenKind::Semicolon, ";"),
            (TokenKind::Function, "function"),
            (TokenKind::Identifier, "get_value"),
            (TokenKind::LeftParen, "("),
            (TokenKind::RightParen, ")"),
            (TokenKind::LeftBrace, "{"),
            (TokenKind::Return, "return"),
            (TokenKind::Null, "null"),
            (TokenKind::RightBrace, "}"),
        ],
    );
}

#[test]
fn numbers_and_ranges() {
    assert_tokens(
        "10 3.14 1..10 1..=10",
        &[
            (TokenKind::Integer, "10"),
            (TokenKind::Float, "3.14"),
            (TokenKind::Integer, "1"),
            (TokenKind::Range, ".."),
            (TokenKind::Integer, "10"),
            (TokenKind::Integer, "1"),
            (TokenKind::RangeInclusive, "..="),
            (TokenKind::Integer, "10"),
        ],
    );
}

#[test]
fn strings() {
    assert_tokens(
        r#""hello" "" "hello\nworld" "SENA 🚀""#,
        &[
            (TokenKind::String, "\"hello\""),
            (TokenKind::String, "\"\""),
            (TokenKind::String, r#""hello\nworld""#),
            (TokenKind::String, "\"SENA 🚀\""),
        ],
    );
}

#[test]
fn operators() {
    assert_tokens(
        "+ - * / % = == != < > <= >= && || ! => | ?",
        &[
            (TokenKind::Plus, "+"),
            (TokenKind::Minus, "-"),
            (TokenKind::Star, "*"),
            (TokenKind::Slash, "/"),
            (TokenKind::Percent, "%"),
            (TokenKind::Equal, "="),
            (TokenKind::EqualEqual, "=="),
            (TokenKind::NotEqual, "!="),
            (TokenKind::LessThan, "<"),
            (TokenKind::GreaterThan, ">"),
            (TokenKind::LessThanOrEqual, "<="),
            (TokenKind::GreaterThanOrEqual, ">="),
            (TokenKind::And, "&&"),
            (TokenKind::Or, "||"),
            (TokenKind::Not, "!"),
            (TokenKind::Arrow, "=>"),
            (TokenKind::Pipe, "|"),
            (TokenKind::Question, "?"),
        ],
    );
}

#[test]
fn delimiters() {
    assert_tokens(
        "() {} [] : , . ;",
        &[
            (TokenKind::LeftParen, "("),
            (TokenKind::RightParen, ")"),
            (TokenKind::LeftBrace, "{"),
            (TokenKind::RightBrace, "}"),
            (TokenKind::LeftBracket, "["),
            (TokenKind::RightBracket, "]"),
            (TokenKind::Colon, ":"),
            (TokenKind::Comma, ","),
            (TokenKind::Dot, "."),
            (TokenKind::Semicolon, ";"),
        ],
    );
}

#[test]
fn comments() {
    assert_tokens(
        "let x = 10 // line comment\n/* block comment */ let y = 20",
        &[
            (TokenKind::Let, "let"),
            (TokenKind::Identifier, "x"),
            (TokenKind::Equal, "="),
            (TokenKind::Integer, "10"),
            (TokenKind::Newline, "\n"),
            (TokenKind::Let, "let"),
            (TokenKind::Identifier, "y"),
            (TokenKind::Equal, "="),
            (TokenKind::Integer, "20"),
        ],
    );
}

#[test]
fn whitespace_and_newlines() {
    assert_tokens(
        "let   x\t=\t10\n\nlet y = 20",
        &[
            (TokenKind::Let, "let"),
            (TokenKind::Identifier, "x"),
            (TokenKind::Equal, "="),
            (TokenKind::Integer, "10"),
            (TokenKind::Newline, "\n"),
            (TokenKind::Newline, "\n"),
            (TokenKind::Let, "let"),
            (TokenKind::Identifier, "y"),
            (TokenKind::Equal, "="),
            (TokenKind::Integer, "20"),
        ],
    );
}

#[test]
fn complete_function() {
    assert_tokens(
        "function sum(a: int, b: int): int { return a + b }",
        &[
            (TokenKind::Function, "function"),
            (TokenKind::Identifier, "sum"),
            (TokenKind::LeftParen, "("),
            (TokenKind::Identifier, "a"),
            (TokenKind::Colon, ":"),
            (TokenKind::Identifier, "int"),
            (TokenKind::Comma, ","),
            (TokenKind::Identifier, "b"),
            (TokenKind::Colon, ":"),
            (TokenKind::Identifier, "int"),
            (TokenKind::RightParen, ")"),
            (TokenKind::Colon, ":"),
            (TokenKind::Identifier, "int"),
            (TokenKind::LeftBrace, "{"),
            (TokenKind::Return, "return"),
            (TokenKind::Identifier, "a"),
            (TokenKind::Plus, "+"),
            (TokenKind::Identifier, "b"),
            (TokenKind::RightBrace, "}"),
        ],
    );
}

#[test]
fn token_spans() {
    let tokens = Lexer::new("let x = 10").tokenize().unwrap();

    assert_eq!((tokens[0].span.start, tokens[0].span.end), (0, 3));
    assert_eq!((tokens[1].span.start, tokens[1].span.end), (4, 5));
    assert_eq!((tokens[2].span.start, tokens[2].span.end), (6, 7));
    assert_eq!((tokens[3].span.start, tokens[3].span.end), (8, 10));
}

#[test]
fn invalid_inputs() {
    assert!(Lexer::new("\"unfinished").tokenize().is_err());
    assert!(Lexer::new("/* unfinished").tokenize().is_err());
    assert!(Lexer::new("@").tokenize().is_err());
    assert!(Lexer::new("\"hello\nworld\"").tokenize().is_err());
}

#[test]
fn empty_source() {
    let tokens = Lexer::new("").tokenize().unwrap();

    assert_eq!(tokens.len(), 1);
    assert_eq!(tokens[0].kind, TokenKind::Eof);
    assert_eq!(tokens[0].lexeme, "");
}

#[test]
fn complex_expression() {
    assert_tokens(
        "let result = (age >= 18 && active) || admin",
        &[
            (TokenKind::Let, "let"),
            (TokenKind::Identifier, "result"),
            (TokenKind::Equal, "="),
            (TokenKind::LeftParen, "("),
            (TokenKind::Identifier, "age"),
            (TokenKind::GreaterThanOrEqual, ">="),
            (TokenKind::Integer, "18"),
            (TokenKind::And, "&&"),
            (TokenKind::Identifier, "active"),
            (TokenKind::RightParen, ")"),
            (TokenKind::Or, "||"),
            (TokenKind::Identifier, "admin"),
        ],
    );
}

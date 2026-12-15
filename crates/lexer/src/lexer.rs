use sena_diagnostics::Span;

use crate::{LexerError, LexerErrorKind, token::Token, token_kind::TokenKind};

pub struct Lexer<'a> {
    source: &'a str,
    pos: usize,
    tokens: Vec<Token<'a>>,
}

impl<'a> Lexer<'a> {
    pub fn new(source: &'a str) -> Self {
        Self {
            source,
            pos: 0,
            tokens: Vec::new(),
        }
    }

    // Navigation

    pub fn peek(&self) -> Option<u8> {
        self.source.as_bytes().get(self.pos).copied()
    }

    pub fn peek_next(&self) -> Option<u8> {
        self.source.as_bytes().get(self.pos + 1).copied()
    }

    pub fn advance(&mut self) {
        if !self.is_at_end() {
            self.pos += 1;
        }
    }

    pub fn is_at_end(&self) -> bool {
        self.pos >= self.source.len()
    }

    pub fn skip_whitespace(&mut self) {
        while matches!(self.peek(), Some(b' ' | b'\t' | b'\r')) {
            self.advance();
        }
    }

    // Reading

    pub fn read_identifier(&mut self) -> &'a str {
        let start = self.pos;

        while let Some(b) = self.peek() {
            if b.is_ascii_alphanumeric() || b == b'_' {
                self.advance();
            } else {
                break;
            }
        }

        &self.source[start..self.pos]
    }

    pub fn read_number(&mut self) -> Result<&'a str, LexerError> {
        let start = self.pos;
        let mut has_decimal = false;

        while let Some(b) = self.peek() {
            if b.is_ascii_digit() {
                self.advance();
            } else if b == b'.'
                && !has_decimal
                && self.peek_next().is_some_and(|next| next.is_ascii_digit())
            {
                has_decimal = true;
                self.advance();
            } else {
                break;
            }
        }

        if self
            .peek()
            .is_some_and(|b| b.is_ascii_alphabetic() || b == b'_')
        {
            while let Some(b) = self.peek() {
                if b.is_ascii_alphanumeric() || b == b'_' {
                    self.advance();
                } else {
                    break;
                }
            }

            return Err(LexerError::new(
                LexerErrorKind::InvalidNumber,
                Span::new(start, self.pos),
            ));
        }

        if has_decimal
            && self.peek() == Some(b'.')
            && self.peek_next().is_some_and(|next| next.is_ascii_digit())
        {
            while let Some(b) = self.peek() {
                if b.is_ascii_digit() || b == b'.' {
                    self.advance();
                } else {
                    break;
                }
            }

            return Err(LexerError::new(
                LexerErrorKind::InvalidNumber,
                Span::new(start, self.pos),
            ));
        }

        Ok(&self.source[start..self.pos])
    }

    pub fn read_string(&mut self) -> Result<&'a str, LexerError> {
        let start = self.pos;

        self.advance();

        while let Some(b) = self.peek() {
            match b {
                b'"' => {
                    self.advance();
                    return Ok(&self.source[start..self.pos]);
                }

                b'\\' => {
                    let escape_start = self.pos;

                    self.advance();

                    let Some(escaped) = self.peek() else {
                        break;
                    };

                    self.advance();

                    if !matches!(escaped, b'n' | b't' | b'r' | b'0' | b'\\' | b'"') {
                        return Err(LexerError::new(
                            LexerErrorKind::InvalidEscapeSequence,
                            Span::new(escape_start, self.pos),
                        ));
                    }
                }

                b'\n' | b'\r' => {
                    return Err(LexerError::new(
                        LexerErrorKind::UnterminatedString,
                        Span::new(start, self.pos),
                    ));
                }

                _ => self.advance(),
            }
        }

        Err(LexerError::new(
            LexerErrorKind::UnterminatedString,
            Span::new(start, self.pos),
        ))
    }

    pub fn read_comment(&mut self) -> Result<&'a str, LexerError> {
        let start = self.pos;
        let is_block = self.peek_next() == Some(b'*');

        self.advance();
        self.advance();

        if is_block {
            while !self.is_at_end() {
                if self.peek() == Some(b'*') && self.peek_next() == Some(b'/') {
                    self.advance();
                    self.advance();

                    return Ok(&self.source[start..self.pos]);
                }

                self.advance();
            }

            return Err(LexerError::new(
                LexerErrorKind::UnterminatedBlockComment,
                Span::new(start, self.pos),
            ));
        }

        while let Some(b) = self.peek() {
            if b == b'\n' {
                break;
            }

            self.advance();
        }

        Ok(&self.source[start..self.pos])
    }

    // Keywords

    pub fn keyword_kind(lexeme: &str) -> TokenKind {
        match lexeme {
            "let" => TokenKind::Let,
            "var" => TokenKind::Var,
            "const" => TokenKind::Const,

            "function" => TokenKind::Function,
            "return" => TokenKind::Return,
            "async" => TokenKind::Async,
            "await" => TokenKind::Await,

            "if" => TokenKind::If,
            "else" => TokenKind::Else,
            "match" => TokenKind::Match,
            "for" => TokenKind::For,
            "while" => TokenKind::While,
            "loop" => TokenKind::Loop,
            "break" => TokenKind::Break,
            "continue" => TokenKind::Continue,
            "in" => TokenKind::In,

            "struct" => TokenKind::Struct,
            "enum" => TokenKind::Enum,
            "trait" => TokenKind::Trait,
            "impl" => TokenKind::Impl,
            "type" => TokenKind::Type,
            "self" => TokenKind::SelfValue,

            "fail" => TokenKind::Fail,

            "module" => TokenKind::Module,
            "import" => TokenKind::Import,
            "public" => TokenKind::Public,
            "from" => TokenKind::From,
            "as" => TokenKind::As,

            "true" => TokenKind::True,
            "false" => TokenKind::False,
            "null" => TokenKind::Null,

            _ => TokenKind::Identifier,
        }
    }

    // Operators

    pub fn read_operator(&mut self) -> Option<TokenKind> {
        let current = self.peek()?;
        let next = self.peek_next();

        let kind = match (current, next) {
            (b'=', Some(b'>')) => {
                self.advance();
                self.advance();
                return Some(TokenKind::Arrow);
            }

            (b'.', Some(b'.')) => {
                self.advance();
                self.advance();

                if self.peek() == Some(b'=') {
                    self.advance();
                    return Some(TokenKind::RangeInclusive);
                }

                return Some(TokenKind::Range);
            }

            (b'+', Some(b'=')) => {
                self.advance();
                self.advance();
                return Some(TokenKind::PlusEqual);
            }

            (b'-', Some(b'=')) => {
                self.advance();
                self.advance();
                return Some(TokenKind::MinusEqual);
            }

            (b'*', Some(b'=')) => {
                self.advance();
                self.advance();
                return Some(TokenKind::StarEqual);
            }

            (b'/', Some(b'=')) => {
                self.advance();
                self.advance();
                return Some(TokenKind::SlashEqual);
            }

            (b'%', Some(b'=')) => {
                self.advance();
                self.advance();
                return Some(TokenKind::PercentEqual);
            }

            (b'=', Some(b'=')) => {
                self.advance();
                self.advance();
                return Some(TokenKind::EqualEqual);
            }

            (b'!', Some(b'=')) => {
                self.advance();
                self.advance();
                return Some(TokenKind::NotEqual);
            }

            (b'<', Some(b'=')) => {
                self.advance();
                self.advance();
                return Some(TokenKind::LessThanOrEqual);
            }

            (b'>', Some(b'=')) => {
                self.advance();
                self.advance();
                return Some(TokenKind::GreaterThanOrEqual);
            }

            (b'&', Some(b'&')) => {
                self.advance();
                self.advance();
                return Some(TokenKind::And);
            }

            (b'|', Some(b'|')) => {
                self.advance();
                self.advance();
                return Some(TokenKind::Or);
            }

            _ => match current {
                b'+' => TokenKind::Plus,
                b'-' => TokenKind::Minus,
                b'*' => TokenKind::Star,
                b'/' => TokenKind::Slash,
                b'%' => TokenKind::Percent,
                b'=' => TokenKind::Equal,
                b'!' => TokenKind::Not,
                b'<' => TokenKind::LessThan,
                b'>' => TokenKind::GreaterThan,
                b'|' => TokenKind::Pipe,
                b'?' => TokenKind::Question,

                _ => return None,
            },
        };

        self.advance();

        Some(kind)
    }

    // Delimiters

    pub fn read_delimiter(&mut self) -> Option<TokenKind> {
        let kind = match self.peek()? {
            b'(' => TokenKind::LeftParen,
            b')' => TokenKind::RightParen,
            b'{' => TokenKind::LeftBrace,
            b'}' => TokenKind::RightBrace,
            b'[' => TokenKind::LeftBracket,
            b']' => TokenKind::RightBracket,

            b':' => TokenKind::Colon,
            b',' => TokenKind::Comma,
            b'.' => TokenKind::Dot,
            b';' => TokenKind::Semicolon,

            _ => return None,
        };

        self.advance();

        Some(kind)
    }

    // Token construction

    pub fn add_token(&mut self, start_pos: usize, end_pos: usize, kind: TokenKind) {
        self.tokens.push(Token {
            kind,
            lexeme: &self.source[start_pos..end_pos],
            span: Span::new(start_pos, end_pos),
        });
    }

    // Tokenization

    pub fn advance_token(&mut self) -> Result<(), LexerError> {
        self.skip_whitespace();

        if self.is_at_end() {
            return Ok(());
        }

        let start_pos = self.pos;

        let kind = match self.peek() {
            Some(b'\n') => {
                self.advance();
                TokenKind::Newline
            }

            Some(b) if b.is_ascii_alphabetic() || b == b'_' => {
                let lexeme = self.read_identifier();
                Self::keyword_kind(lexeme)
            }

            Some(b) if b.is_ascii_digit() => {
                let number = self.read_number()?;

                if number.contains('.') {
                    TokenKind::Float
                } else {
                    TokenKind::Integer
                }
            }

            Some(b'"') => {
                self.read_string()?;
                TokenKind::String
            }

            Some(b'/') if matches!(self.peek_next(), Some(b'/' | b'*')) => {
                self.read_comment()?;
                return Ok(());
            }

            Some(b'.') => match self.read_operator() {
                Some(kind) => kind,
                None => self.read_delimiter().unwrap(),
            },

            Some(b) if b"+-*/%=!<>&|?".contains(&b) => self.read_operator().ok_or_else(|| {
                LexerError::new(
                    LexerErrorKind::InvalidOperator,
                    Span::new(start_pos, start_pos + 1),
                )
            })?,

            Some(_) => {
                if let Some(kind) = self.read_delimiter() {
                    kind
                } else {
                    let character = self.source[self.pos..].chars().next().unwrap();

                    let end_pos = self.pos + character.len_utf8();

                    self.pos = end_pos;

                    return Err(LexerError::new(
                        LexerErrorKind::UnexpectedCharacter,
                        Span::new(start_pos, end_pos),
                    ));
                }
            }

            None => return Ok(()),
        };

        self.add_token(start_pos, self.pos, kind);

        Ok(())
    }

    pub fn tokenize(&mut self) -> Result<Vec<Token<'a>>, LexerError> {
        while !self.is_at_end() {
            self.advance_token()?;
        }

        self.add_token(self.pos, self.pos, TokenKind::Eof);

        Ok(std::mem::take(&mut self.tokens))
    }
}

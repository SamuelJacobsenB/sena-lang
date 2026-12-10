use sena_lexer::{Lexer, print_tokens};

pub fn compile(source: &str) -> Result<(), sena_lexer::LexerError> {
    let tokens = Lexer::new(source).tokenize()?;

    print_tokens(&tokens);

    Ok(())
}

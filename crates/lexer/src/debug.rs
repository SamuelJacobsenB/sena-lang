use crate::token::Token;

pub fn print_tokens(tokens: &[Token]) {
    println!("===== TOKENS =====");

    for token in tokens {
        println!(
            "{:?} | '{}' | {}..{}",
            token.kind, token.lexeme, token.span.start, token.span.end
        );
    }

    println!("==================");
}

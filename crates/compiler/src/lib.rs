use sena_lexer::Lexer;
use sena_parser::Parser;

mod error;

pub use error::CompilerError;
pub use sena_diagnostics::{Renderer, Source};

pub fn compile(source: &str) -> Result<(), CompilerError> {
    let _source_file = Source::new("main.sena", source);

    let tokens = Lexer::new(source).tokenize()?;

    let _ast = Parser::new(&tokens).parse()?;

    Ok(())
}

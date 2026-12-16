use sena_compiler::{CompilerError, Renderer, Source, compile};

fn main() {
    let source = r#"
        trait Repository<T> {
            function find(id: int): T?
        }

        impl<T> Repository<T> for Database<T> {
            function find(id: int): T? {
                return null
            }
        }
    "#;

    let source_file = Source::new("main.sena", source);
    let renderer = Renderer::new();

    match compile(source) {
        Ok(()) => println!("Compilation successful!"),
        Err(CompilerError::Diagnostics(diagnostics)) => {
            for diagnostic in diagnostics {
                eprintln!("{}", renderer.render(&diagnostic, &source_file));
            }

            std::process::exit(1);
        }
        Err(CompilerError::Internal(message)) => {
            eprintln!("Internal compiler error: {message}");
            std::process::exit(1);
        }
    }
}

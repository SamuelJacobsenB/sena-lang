use sena_compiler::{CompilerError, Renderer, Source, compile};

fn main() {
    let source = r#"
        let user_age: int = 18;
        if user_age >= 18 {
            print("Hello, World!");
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

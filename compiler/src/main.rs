fn main() {
    let source = "let user_age = 18";

    if let Err(error) = sena_compiler::compile(source) {
        eprintln!("Compilation error: {error}");
    }
}

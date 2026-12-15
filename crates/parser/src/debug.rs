use sena_ast::statement::Statement;

pub fn print_statements(statements: &[Statement]) {
    println!("===== SENA AST =====");

    for (index, statement) in statements.iter().enumerate() {
        println!("\nStatement {}:", index + 1);
        print_statement(statement, 1);
    }

    println!("\n====================");
}

fn print_statement(statement: &Statement, depth: usize) {
    let indent = "    ".repeat(depth);

    println!("{indent}{statement:#?}");
}

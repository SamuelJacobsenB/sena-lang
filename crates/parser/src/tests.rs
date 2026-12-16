use super::*;

use sena_ast::{
    expression::{BinaryOperator, Expression, Literal},
    statement::{ImportDeclaration, ImportItem, ModuleDeclaration, Statement, VariableKind},
    types::{PrimitiveType, Type},
};
use sena_lexer::{Lexer, TokenKind};

fn parse_program(source: &str) -> Result<Vec<Statement>, String> {
    let tokens = Lexer::new(source)
        .tokenize()
        .map_err(|error| error.to_string())?;

    let mut parser = Parser::new(&tokens);

    parser.parse().map_err(|error| error.to_string())
}

fn parse(source: &str) -> Result<Statement, String> {
    let mut statements = parse_program(source)?;

    if statements.len() != 1 {
        return Err(format!(
            "Expected exactly one statement, found {}",
            statements.len()
        ));
    }

    Ok(statements.remove(0))
}

#[test]
fn test_peek_does_not_consume_token() {
    let tokens = Lexer::new("let").tokenize().unwrap();
    let parser = Parser::new(&tokens);

    assert_eq!(parser.peek().unwrap().kind, TokenKind::Let);
    assert_eq!(parser.peek().unwrap().kind, TokenKind::Let);
}

#[test]
fn test_peek_next() {
    let tokens = Lexer::new("let age").tokenize().unwrap();
    let parser = Parser::new(&tokens);

    assert_eq!(parser.peek().unwrap().kind, TokenKind::Let);
    assert_eq!(parser.peek_next().unwrap().kind, TokenKind::Identifier);
}

#[test]
fn test_advance_consumes_token() {
    let tokens = Lexer::new("let age").tokenize().unwrap();
    let mut parser = Parser::new(&tokens);

    assert_eq!(parser.advance().unwrap().kind, TokenKind::Let);
    assert_eq!(parser.peek().unwrap().kind, TokenKind::Identifier);
}

#[test]
fn test_advance_does_not_consume_eof() {
    let tokens = Lexer::new("").tokenize().unwrap();
    let mut parser = Parser::new(&tokens);

    assert!(parser.is_at_end());
    assert!(parser.advance().is_none());
    assert!(parser.is_at_end());
}

#[test]
fn test_check_token() {
    let tokens = Lexer::new("let").tokenize().unwrap();
    let parser = Parser::new(&tokens);

    assert!(parser.check(&TokenKind::Let));
    assert!(!parser.check(&TokenKind::Var));
}

#[test]
fn test_match_token() {
    let tokens = Lexer::new("let").tokenize().unwrap();
    let mut parser = Parser::new(&tokens);

    assert!(parser.match_token(&TokenKind::Let));
    assert!(parser.is_at_end());
}

#[test]
fn test_match_token_does_not_consume_non_matching_token() {
    let tokens = Lexer::new("let").tokenize().unwrap();
    let mut parser = Parser::new(&tokens);

    assert!(!parser.match_token(&TokenKind::Var));
    assert_eq!(parser.peek().unwrap().kind, TokenKind::Let);
}

#[test]
fn test_skip_separators() {
    let tokens = Lexer::new("\n\n;let").tokenize().unwrap();
    let mut parser = Parser::new(&tokens);

    parser.skip_separators();

    assert_eq!(parser.peek().unwrap().kind, TokenKind::Let);
}

#[test]
fn test_consume_expected_token() {
    let tokens = Lexer::new("let").tokenize().unwrap();
    let mut parser = Parser::new(&tokens);

    assert_eq!(
        parser.consume(&TokenKind::Let).unwrap().kind,
        TokenKind::Let
    );

    assert!(parser.is_at_end());
}

#[test]
fn test_consume_unexpected_token() {
    let tokens = Lexer::new("let").tokenize().unwrap();
    let mut parser = Parser::new(&tokens);

    assert!(parser.consume(&TokenKind::Var).is_err());
    assert_eq!(parser.peek().unwrap().kind, TokenKind::Let);
}

#[test]
fn test_parse_empty_program() {
    let statements = parse_program("").unwrap();

    assert!(statements.is_empty());
}

#[test]
fn test_parse_program_with_only_separators() {
    let statements = parse_program("\n\n;;;\n").unwrap();

    assert!(statements.is_empty());
}

#[test]
fn test_parse_multiple_statements() {
    let statements = parse_program(
        "let age = 18\n\
         let name = \"Samuel\"\n\
         var active = true",
    )
    .unwrap();

    assert_eq!(statements.len(), 3);

    assert!(matches!(statements[0], Statement::VariableDeclaration(_)));

    assert!(matches!(statements[1], Statement::VariableDeclaration(_)));

    assert!(matches!(statements[2], Statement::VariableDeclaration(_)));
}

#[test]
fn test_parse_multiple_statements_with_semicolons() {
    let statements =
        parse_program("let age = 18; let name = \"Samuel\"; var active = true;").unwrap();

    assert_eq!(statements.len(), 3);
}

#[test]
fn test_parse_mixed_statement_separators() {
    let statements = parse_program(
        "let age = 18;\n\
         let name = \"Samuel\"\n\
         var active = true;",
    )
    .unwrap();

    assert_eq!(statements.len(), 3);
}

#[test]
fn test_parse_rejects_multiple_statements_when_single_expected() {
    assert!(parse("let age = 18\nlet name = \"Samuel\"").is_err());
}

#[test]
fn test_parse_rejects_trailing_identifier() {
    assert!(parse("let age = 18 unexpected").is_err());
}

#[test]
fn test_parse_rejects_trailing_expression() {
    assert!(parse("let age = 18 20").is_err());
}

#[test]
fn test_parse_rejects_trailing_import_token() {
    assert!(parse("import database unexpected").is_err());
}

#[test]
fn test_let_declaration() {
    let statement = parse("let age = 18").unwrap();

    match statement {
        Statement::VariableDeclaration(declaration) => {
            assert_eq!(declaration.kind, VariableKind::Let);
            assert_eq!(declaration.name, "age");
            assert!(declaration.type_annotation.is_none());

            assert!(matches!(
                declaration.initializer,
                Some(Expression::Literal(Literal::Integer(18)))
            ));
        }
        _ => panic!("Expected variable declaration"),
    }
}

#[test]
fn test_var_declaration() {
    let statement = parse("var age: int = 18").unwrap();

    match statement {
        Statement::VariableDeclaration(declaration) => {
            assert_eq!(declaration.kind, VariableKind::Var);
            assert_eq!(declaration.name, "age");

            assert!(matches!(
                declaration.type_annotation,
                Some(Type::Primitive(PrimitiveType::I32))
            ));

            assert!(matches!(
                declaration.initializer,
                Some(Expression::Literal(Literal::Integer(18)))
            ));
        }
        _ => panic!("Expected variable declaration"),
    }
}

#[allow(clippy::approx_constant)]
#[test]
fn test_const_declaration() {
    let statement = parse("const PI: float = 3.14").unwrap();

    match statement {
        Statement::VariableDeclaration(declaration) => {
            assert_eq!(declaration.kind, VariableKind::Const);
            assert_eq!(declaration.name, "PI");

            assert!(matches!(
                declaration.type_annotation,
                Some(Type::Primitive(PrimitiveType::F32))
            ));

            match declaration.initializer {
                Some(Expression::Literal(Literal::Float(value))) => {
                    assert!(
                        (value - 3.14).abs() < 0.000001,
                        "Expected 3.14, got {value}"
                    );
                }
                _ => panic!("Expected float literal initializer"),
            }
        }
        _ => panic!("Expected variable declaration"),
    }
}

#[test]
fn test_variable_without_initializer() {
    let statement = parse("var age: int").unwrap();

    match statement {
        Statement::VariableDeclaration(declaration) => {
            assert_eq!(declaration.name, "age");
            assert!(declaration.initializer.is_none());
        }
        _ => panic!("Expected variable declaration"),
    }
}

#[test]
fn test_variable_without_type_annotation() {
    let statement = parse("let name = \"Samuel\"").unwrap();

    match statement {
        Statement::VariableDeclaration(declaration) => {
            assert_eq!(declaration.name, "name");
            assert!(declaration.type_annotation.is_none());
            assert!(declaration.initializer.is_some());
        }
        _ => panic!("Expected variable declaration"),
    }
}

#[test]
fn test_variable_with_complex_expression() {
    let statement = parse("let result = 10 + 20 * 2").unwrap();

    match statement {
        Statement::VariableDeclaration(declaration) => {
            assert!(matches!(
                declaration.initializer,
                Some(Expression::Binary(_))
            ));
        }
        _ => panic!("Expected variable declaration"),
    }
}

#[test]
fn test_variable_with_parenthesized_expression() {
    let statement = parse("let result = (10 + 20) * 2").unwrap();

    match statement {
        Statement::VariableDeclaration(declaration) => {
            assert!(matches!(
                declaration.initializer,
                Some(Expression::Binary(_))
            ));
        }
        _ => panic!("Expected variable declaration"),
    }
}

#[test]
fn test_expression_statement() {
    let statement = parse("10 + 20").unwrap();

    assert!(matches!(
        statement,
        Statement::Expression(Expression::Binary(binary))
            if binary.operator == BinaryOperator::Add
    ));
}

#[test]
fn test_function_call_statement() {
    let statement = parse("print(\"Hello\")").unwrap();

    assert!(matches!(
        statement,
        Statement::Expression(Expression::Call(_))
    ));
}

#[test]
fn test_assignment_statement() {
    let statement = parse("age = 18").unwrap();

    assert!(matches!(
        statement,
        Statement::Expression(Expression::Assignment(_))
    ));
}

#[test]
fn test_member_expression_statement() {
    let statement = parse("user.name").unwrap();

    assert!(matches!(
        statement,
        Statement::Expression(Expression::Member(_))
    ));
}

#[test]
fn test_chained_member_expression() {
    let statement = parse("user.profile.name").unwrap();

    assert!(matches!(
        statement,
        Statement::Expression(Expression::Member(_))
    ));
}

#[test]
fn test_index_expression_statement() {
    let statement = parse("items[0]").unwrap();

    assert!(matches!(
        statement,
        Statement::Expression(Expression::Index(_))
    ));
}

#[test]
fn test_chained_postfix_expression() {
    let statement = parse("users[0].name").unwrap();

    assert!(matches!(
        statement,
        Statement::Expression(Expression::Member(_))
    ));
}

#[test]
fn test_chained_function_calls() {
    let statement = parse("get_user().profile()").unwrap();

    assert!(matches!(
        statement,
        Statement::Expression(Expression::Call(_))
    ));
}

#[test]
fn test_empty_block() {
    let statement = parse("{}").unwrap();

    match statement {
        Statement::Block(block) => {
            assert!(block.statements.is_empty());
        }
        _ => panic!("Expected block"),
    }
}

#[test]
fn test_block_with_statements() {
    let statement = parse(
        "{\n\
            let age = 18\n\
            print(age)\n\
        }",
    )
    .unwrap();

    match statement {
        Statement::Block(block) => {
            assert_eq!(block.statements.len(), 2);

            assert!(matches!(
                block.statements[0],
                Statement::VariableDeclaration(_)
            ));

            assert!(matches!(block.statements[1], Statement::Expression(_)));
        }
        _ => panic!("Expected block"),
    }
}

#[test]
fn test_nested_blocks() {
    let statement = parse(
        "{\n\
            {\n\
                let age = 18\n\
            }\n\
        }",
    )
    .unwrap();

    match statement {
        Statement::Block(block) => {
            assert_eq!(block.statements.len(), 1);
            assert!(matches!(block.statements[0], Statement::Block(_)));
        }
        _ => panic!("Expected block"),
    }
}

#[test]
fn test_block_with_semicolon_separators() {
    let statement = parse("{ let age = 18; let name = \"Samuel\"; }").unwrap();

    match statement {
        Statement::Block(block) => {
            assert_eq!(block.statements.len(), 2);
        }
        _ => panic!("Expected block"),
    }
}

#[test]
fn test_return_without_value() {
    let statement = parse("return").unwrap();

    match statement {
        Statement::Return(return_statement) => {
            assert!(return_statement.value.is_none());
        }
        _ => panic!("Expected return statement"),
    }
}

#[test]
fn test_return_with_value() {
    let statement = parse("return 18").unwrap();

    match statement {
        Statement::Return(return_statement) => {
            assert!(matches!(
                return_statement.value,
                Some(Expression::Literal(Literal::Integer(18)))
            ));
        }
        _ => panic!("Expected return statement"),
    }
}

#[test]
fn test_return_with_expression() {
    let statement = parse("return 10 + 20").unwrap();

    match statement {
        Statement::Return(return_statement) => {
            assert!(matches!(
                return_statement.value,
                Some(Expression::Binary(_))
            ));
        }
        _ => panic!("Expected return statement"),
    }
}

#[test]
fn test_fail_statement() {
    let statement = parse("fail \"Something went wrong\"").unwrap();

    match statement {
        Statement::Fail(fail_statement) => {
            assert!(matches!(
                fail_statement.value,
                Expression::Literal(Literal::String(_))
            ));
        }
        _ => panic!("Expected fail statement"),
    }
}

#[test]
fn test_fail_with_expression() {
    let statement = parse("fail error_message").unwrap();

    match statement {
        Statement::Fail(fail_statement) => {
            assert!(matches!(fail_statement.value, Expression::Identifier(_)));
        }
        _ => panic!("Expected fail statement"),
    }
}

#[test]
fn test_if_statement() {
    let statement = parse("if true { return 1 }").unwrap();

    match statement {
        Statement::Expression(Expression::If(if_expression)) => {
            assert!(matches!(
                *if_expression.condition,
                Expression::Literal(Literal::Boolean(true))
            ));

            assert!(if_expression.else_branch.is_none());
            assert!(!if_expression.then_branch.statements.is_empty());
        }
        _ => panic!("Expected if expression"),
    }
}

#[test]
fn test_if_else_expression_statement() {
    let statement = parse("if true { return 1 } else { return 0 }").unwrap();

    match statement {
        Statement::Expression(Expression::If(if_expression)) => {
            assert!(if_expression.else_branch.is_some());
        }
        _ => panic!("Expected if expression"),
    }
}

#[test]
fn test_if_else_if_expression() {
    let statement =
        parse("if age < 18 { return 0 } else if age < 60 { return 1 } else { return 2 }").unwrap();

    match statement {
        Statement::Expression(Expression::If(if_expression)) => {
            assert!(if_expression.else_branch.is_some());
        }
        _ => panic!("Expected if expression"),
    }
}

#[test]
fn test_while_statement() {
    let statement = parse("while true { break }").unwrap();

    match statement {
        Statement::While(while_statement) => {
            assert!(matches!(
                while_statement.condition,
                Expression::Literal(Literal::Boolean(true))
            ));

            assert!(matches!(*while_statement.body, Statement::Block(_)));
        }
        _ => panic!("Expected while statement"),
    }
}

#[test]
fn test_while_with_complex_condition() {
    let statement = parse("while age > 0 && active { age -= 1 }").unwrap();

    assert!(matches!(statement, Statement::While(_)));
}

#[test]
fn test_for_statement() {
    let statement = parse("for item in items { continue }").unwrap();

    match statement {
        Statement::For(for_statement) => {
            assert_eq!(for_statement.variable, "item");
            assert!(matches!(for_statement.iterable, Expression::Identifier(_)));
            assert!(matches!(*for_statement.body, Statement::Block(_)));
        }
        _ => panic!("Expected for statement"),
    }
}

#[test]
fn test_for_with_range() {
    let statement = parse("for item in 0..10 { print(item) }").unwrap();

    match statement {
        Statement::For(for_statement) => {
            assert!(matches!(for_statement.iterable, Expression::Range(_)));
        }
        _ => panic!("Expected for statement"),
    }
}

#[test]
fn test_for_with_inclusive_range() {
    let statement = parse("for item in 0..=10 { print(item) }").unwrap();

    match statement {
        Statement::For(for_statement) => {
            assert!(matches!(for_statement.iterable, Expression::Range(_)));
        }
        _ => panic!("Expected for statement"),
    }
}

#[test]
fn test_loop_statement() {
    let statement = parse("loop { break }").unwrap();

    assert!(matches!(
        statement,
        Statement::Expression(Expression::Loop(_))
    ));
}

#[test]
fn test_break_statement() {
    let statement = parse("break").unwrap();

    assert!(matches!(statement, Statement::Break(_)));
}

#[test]
fn test_continue_statement() {
    let statement = parse("continue").unwrap();

    assert!(matches!(statement, Statement::Continue));
}

#[test]
fn test_module_declaration() {
    let statement = parse("module users").unwrap();

    match statement {
        Statement::Module(ModuleDeclaration { path }) => {
            assert_eq!(path, vec!["users"]);
        }
        _ => panic!("Expected module declaration"),
    }
}

#[test]
fn test_nested_module_declaration() {
    let statement = parse("module database.connection").unwrap();

    match statement {
        Statement::Module(ModuleDeclaration { path }) => {
            assert_eq!(path, vec!["database", "connection"]);
        }
        _ => panic!("Expected module declaration"),
    }
}

#[test]
fn test_deeply_nested_module_declaration() {
    let statement = parse("module database.connection.postgres").unwrap();

    match statement {
        Statement::Module(ModuleDeclaration { path }) => {
            assert_eq!(path, vec!["database", "connection", "postgres"]);
        }
        _ => panic!("Expected module declaration"),
    }
}

#[test]
fn test_import_module() {
    let statement = parse("import database").unwrap();

    match statement {
        Statement::Import(ImportDeclaration { path, items }) => {
            assert_eq!(path, vec!["database"]);
            assert!(items.is_empty());
        }
        _ => panic!("Expected import declaration"),
    }
}

#[test]
fn test_import_nested_module() {
    let statement = parse("import database.connection").unwrap();

    match statement {
        Statement::Import(ImportDeclaration { path, items }) => {
            assert_eq!(path, vec!["database", "connection"]);
            assert!(items.is_empty());
        }
        _ => panic!("Expected import declaration"),
    }
}

#[test]
fn test_import_deeply_nested_module() {
    let statement = parse("import database.connection.postgres").unwrap();

    match statement {
        Statement::Import(ImportDeclaration { path, items }) => {
            assert_eq!(path, vec!["database", "connection", "postgres"]);
            assert!(items.is_empty());
        }
        _ => panic!("Expected import declaration"),
    }
}

#[test]
fn test_import_single_item() {
    let statement = parse("import User from models").unwrap();

    match statement {
        Statement::Import(ImportDeclaration { path, items }) => {
            assert_eq!(path, vec!["models"]);

            assert_eq!(
                items,
                vec![ImportItem {
                    name: "User".to_string(),
                    alias: None,
                }]
            );
        }
        _ => panic!("Expected import declaration"),
    }
}

#[test]
fn test_import_multiple_items() {
    let statement = parse("import User, Admin from models").unwrap();

    match statement {
        Statement::Import(ImportDeclaration { path, items }) => {
            assert_eq!(path, vec!["models"]);

            assert_eq!(
                items,
                vec![
                    ImportItem {
                        name: "User".to_string(),
                        alias: None,
                    },
                    ImportItem {
                        name: "Admin".to_string(),
                        alias: None,
                    },
                ]
            );
        }
        _ => panic!("Expected import declaration"),
    }
}

#[test]
fn test_import_single_item_with_alias() {
    let statement = parse("import User as AppUser from models").unwrap();

    match statement {
        Statement::Import(ImportDeclaration { path, items }) => {
            assert_eq!(path, vec!["models"]);

            assert_eq!(
                items,
                vec![ImportItem {
                    name: "User".to_string(),
                    alias: Some("AppUser".to_string()),
                }]
            );
        }
        _ => panic!("Expected import declaration"),
    }
}

#[test]
fn test_import_multiple_items_with_aliases() {
    let statement = parse("import User as AppUser, Admin as AppAdmin from models").unwrap();

    match statement {
        Statement::Import(ImportDeclaration { path, items }) => {
            assert_eq!(path, vec!["models"]);

            assert_eq!(
                items,
                vec![
                    ImportItem {
                        name: "User".to_string(),
                        alias: Some("AppUser".to_string()),
                    },
                    ImportItem {
                        name: "Admin".to_string(),
                        alias: Some("AppAdmin".to_string()),
                    },
                ]
            );
        }
        _ => panic!("Expected import declaration"),
    }
}

#[test]
fn test_import_multiple_items_with_partial_aliases() {
    let statement = parse("import User as AppUser, Admin from models").unwrap();

    match statement {
        Statement::Import(ImportDeclaration { path, items }) => {
            assert_eq!(path, vec!["models"]);

            assert_eq!(
                items,
                vec![
                    ImportItem {
                        name: "User".to_string(),
                        alias: Some("AppUser".to_string()),
                    },
                    ImportItem {
                        name: "Admin".to_string(),
                        alias: None,
                    },
                ]
            );
        }
        _ => panic!("Expected import declaration"),
    }
}

#[test]
fn test_import_from_nested_module() {
    let statement = parse("import User from models.users").unwrap();

    match statement {
        Statement::Import(ImportDeclaration { path, items }) => {
            assert_eq!(path, vec!["models", "users"]);
            assert_eq!(items.len(), 1);
            assert_eq!(items[0].name, "User");
        }
        _ => panic!("Expected import declaration"),
    }
}

#[test]
fn test_import_multiple_items_from_nested_module() {
    let statement = parse("import User, Admin from application.models.users").unwrap();

    match statement {
        Statement::Import(ImportDeclaration { path, items }) => {
            assert_eq!(path, vec!["application", "models", "users"]);

            assert_eq!(items.len(), 2);
            assert_eq!(items[0].name, "User");
            assert_eq!(items[1].name, "Admin");
        }
        _ => panic!("Expected import declaration"),
    }
}

#[test]
fn test_import_alias_from_nested_module() {
    let statement = parse("import User as AppUser from application.models").unwrap();

    match statement {
        Statement::Import(ImportDeclaration { path, items }) => {
            assert_eq!(path, vec!["application", "models"]);

            assert_eq!(
                items,
                vec![ImportItem {
                    name: "User".to_string(),
                    alias: Some("AppUser".to_string()),
                }]
            );
        }
        _ => panic!("Expected import declaration"),
    }
}

#[test]
fn test_invalid_variable_declaration() {
    assert!(parse("let = 10").is_err());
}

#[test]
fn test_invalid_variable_without_name() {
    assert!(parse("var : int = 10").is_err());
}

#[test]
fn test_invalid_variable_without_type() {
    assert!(parse("let age: = 10").is_err());
}

#[test]
fn test_invalid_variable_without_initializer_expression() {
    assert!(parse("let age =").is_err());
}

#[test]
fn test_invalid_variable_with_extra_assignment() {
    assert!(parse("let age = = 18").is_err());
}

#[test]
fn test_unclosed_block() {
    assert!(parse("{ let age = 18").is_err());
}

#[test]
fn test_unexpected_token_after_block() {
    assert!(parse("{} unexpected").is_err());
}

#[test]
fn test_invalid_return() {
    assert!(parse("return +").is_err());
}

#[test]
fn test_invalid_fail() {
    assert!(parse("fail").is_err());
}

#[test]
fn test_invalid_for_statement() {
    assert!(parse("for item items {}").is_err());
}

#[test]
fn test_invalid_while_statement() {
    assert!(parse("while { break }").is_err());
}

#[test]
fn test_invalid_if_statement() {
    assert!(parse("if { return 1 }").is_err());
}

#[test]
fn test_invalid_module_without_path() {
    assert!(parse("module").is_err());
}

#[test]
fn test_invalid_module_with_trailing_dot() {
    assert!(parse("module database.").is_err());
}

#[test]
fn test_invalid_module_with_numeric_path_segment() {
    assert!(parse("module database.123").is_err());
}

#[test]
fn test_invalid_module_with_double_dot() {
    assert!(parse("module database..connection").is_err());
}

#[test]
fn test_invalid_import_without_path() {
    assert!(parse("import").is_err());
}

#[test]
fn test_invalid_import_with_trailing_dot() {
    assert!(parse("import database.").is_err());
}

#[test]
fn test_invalid_import_with_numeric_path_segment() {
    assert!(parse("import database.123").is_err());
}

#[test]
fn test_invalid_import_with_double_dot() {
    assert!(parse("import database..connection").is_err());
}

#[test]
fn test_invalid_import_without_item() {
    assert!(parse("import from models").is_err());
}

#[test]
fn test_invalid_import_without_module_after_from() {
    assert!(parse("import User from").is_err());
}

#[test]
fn test_invalid_import_without_alias() {
    assert!(parse("import User as from models").is_err());
}

#[test]
fn test_invalid_import_with_missing_item_after_comma() {
    assert!(parse("import User, from models").is_err());
}

#[test]
fn test_invalid_import_with_trailing_comma() {
    assert!(parse("import User, Admin, from models").is_err());
}

#[test]
fn test_invalid_import_with_missing_from() {
    assert!(parse("import User, Admin").is_err());
}

#[test]
fn test_invalid_import_with_missing_alias_identifier() {
    assert!(parse("import User as from models").is_err());
}

#[test]
fn test_invalid_import_with_double_alias() {
    assert!(parse("import User as AppUser as AnotherUser from models").is_err());
}

#[test]
fn test_invalid_import_with_missing_module_segment() {
    assert!(parse("import User from models.").is_err());
}

#[test]
fn test_invalid_if_expressions() {
    for source in [
        "if",
        "if true",
        "if true {",
        "if true {} else",
        "if true {} else if",
        "if true {} else if false",
    ] {
        assert!(parse(source).is_err(), "Expected `{source}` to fail");
    }
}

#[test]
fn test_invalid_loop_and_iteration_statements() {
    for source in [
        "loop",
        "loop {",
        "while true",
        "for item in",
        "for in items {}",
        "for item items {}",
    ] {
        assert!(parse(source).is_err(), "Expected `{source}` to fail");
    }
}

#[test]
fn test_invalid_range_expressions() {
    for source in ["10..=", "..10", "10....20", "10..20..30"] {
        assert!(parse(source).is_err(), "Expected `{source}` to fail");
    }
}

// -----------------------------------------------------------------------------
// Parser robustness tests
// -----------------------------------------------------------------------------

#[test]
fn test_parser_handles_many_statements() {
    let source = (0..100)
        .map(|index| format!("let value{index} = {index}"))
        .collect::<Vec<_>>()
        .join("\n");

    let statements = parse_program(&source).unwrap();

    assert_eq!(statements.len(), 100);
}

#[test]
fn test_parser_handles_many_function_arguments() {
    assert!(parse("foo(1, 2, 3, 4, 5, 6, 7, 8, 9, 10)").is_ok());
}

#[test]
fn test_parser_handles_many_array_elements() {
    let source = format!(
        "[{}]",
        (0..100)
            .map(|value| value.to_string())
            .collect::<Vec<_>>()
            .join(", ")
    );

    assert!(parse(&source).is_ok());
}

#[test]
fn test_parser_handles_deeply_nested_expressions() {
    let source = "let result = (((((10 + 20) * 2) - 5) / 3))";

    assert!(parse(source).is_ok());
}

#[test]
fn test_parser_handles_deeply_nested_blocks() {
    let source = "{{{{{{ let value = 10 }}}}}}";

    assert!(parse(source).is_ok());
}

#[test]
fn test_parser_handles_nested_control_flow() {
    let source = "
        {
            let age = 20

            if age >= 18 {
                while true {
                    break
                }
            }
        }
    ";

    assert!(matches!(parse(source), Ok(Statement::Block(_))));
}

#[test]
fn test_parser_handles_many_separators() {
    let source = "\n\n;;;\nlet value = 10\n\n;;;\nlet other = 20\n";

    let statements = parse_program(source).unwrap();

    assert_eq!(statements.len(), 2);
}

#[test]
fn test_parser_rejects_unexpected_trailing_tokens() {
    for source in [
        "10 20",
        "foo() bar()",
        "let value = 10 unexpected",
        "if true {} unexpected",
        "{} unexpected",
    ] {
        assert!(parse(source).is_err(), "Expected `{source}` to fail");
    }
}

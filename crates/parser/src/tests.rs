use crate::error::ParserError;

use super::*;

use sena_ast::{
    expression::{BinaryOperator, Expression, Literal},
    statement::{ImportDeclaration, ImportItem, ModuleDeclaration, Statement, VariableKind},
    types::{PrimitiveType, Type},
};

use sena_lexer::Lexer;

// Helper

fn parse(source: &str) -> Result<Statement, ParserError> {
    let tokens = Lexer::new(source).tokenize().unwrap();

    let mut parser = Parser::new(&tokens);

    parser.parse_statement()
}

// Variable declarations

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

            assert!(matches!(
                declaration.initializer,
                Some(Expression::Literal(Literal::Float(value)))
                    if (value - 3.14).abs() < f64::EPSILON
            ));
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

// Expression statements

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
fn test_index_expression_statement() {
    let statement = parse("items[0]").unwrap();

    assert!(matches!(
        statement,
        Statement::Expression(Expression::Index(_))
    ));
}

// Blocks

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

// Return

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

// Fail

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

// If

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
// If expressions

#[test]
fn test_if_expression_statement() {
    let statement = parse("if true { return 1 }").unwrap();

    assert!(matches!(
        statement,
        Statement::Expression(Expression::If(_))
    ));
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

// While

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

// For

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

// Loop

#[test]
fn test_loop_statement() {
    let statement = parse("loop { break }").unwrap();

    assert!(matches!(
        statement,
        Statement::Expression(Expression::Loop(_))
    ));
}

// Break and continue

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

// Module declarations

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

// Import entire modules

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

// Selective imports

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

// Selective imports with aliases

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

// Selective imports from nested modules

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

// Invalid variable declarations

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

// Invalid blocks

#[test]
fn test_unclosed_block() {
    assert!(parse("{ let age = 18").is_err());
}

// Invalid return and fail

#[test]
fn test_invalid_return() {
    assert!(parse("return +").is_err());
}

#[test]
fn test_invalid_fail() {
    assert!(parse("fail").is_err());
}

// Invalid control flow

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

// Invalid module declarations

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

// Invalid imports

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

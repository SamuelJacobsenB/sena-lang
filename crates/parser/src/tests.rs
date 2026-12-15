use crate::error::ParserError;

use super::*;

use sena_ast::{
    expression::{BinaryOperator, Expression, Literal},
    statement::{Statement, VariableKind},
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

// If

#[test]
fn test_if_statement() {
    let statement = parse("if true { return 1 }").unwrap();

    match statement {
        Statement::If(if_statement) => {
            assert!(matches!(
                if_statement.condition,
                Expression::Literal(Literal::Boolean(true))
            ));

            assert!(matches!(*if_statement.then_branch, Statement::Block(_)));

            assert!(if_statement.else_branch.is_none());
        }
        _ => panic!("Expected if statement"),
    }
}

#[test]
fn test_if_else_statement() {
    let statement = parse("if true { return 1 } else { return 0 }").unwrap();

    match statement {
        Statement::If(if_statement) => {
            assert!(if_statement.else_branch.is_some());
        }
        _ => panic!("Expected if statement"),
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

// Loop

#[test]
fn test_loop_statement() {
    let statement = parse("loop { break }").unwrap();

    assert!(matches!(statement, Statement::Loop(_)));
}

// Break and continue

#[test]
fn test_break_statement() {
    let statement = parse("break").unwrap();

    assert!(matches!(statement, Statement::Break));
}

#[test]
fn test_continue_statement() {
    let statement = parse("continue").unwrap();

    assert!(matches!(statement, Statement::Continue));
}

// Errors

#[test]
fn test_invalid_variable_declaration() {
    assert!(parse("let = 10").is_err());
}

#[test]
fn test_unclosed_block() {
    assert!(parse("{ let age = 18").is_err());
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

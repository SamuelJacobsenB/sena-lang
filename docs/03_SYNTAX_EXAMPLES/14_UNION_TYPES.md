# UNION TYPES

## Overview

Union types allow a value to represent one of several possible types. They are declared using the `|` operator between two or more types.

The compiler ensures that a value assigned to a union type matches at least one of its declared types.

```sena
let value: int | string = 42

value = "Hello"
```

In this example, `value` can hold either an `int` or a `string`, but it cannot hold a value of an unrelated type.

Union types are useful when working with flexible data structures, API responses, and functions that accept different kinds of input.

## Multiple Types

A union can contain two or more distinct types.

```sena
let value: int | double | string = 42

value = 3.14
value = "Hello"
```

The compiler validates every assignment against the declared union.

Union types can also be used in function parameters, return types, and other type declarations.

```sena
function format_value(value: int | double | string): string {
    // Implementation
}
```

## Type Checking

When a value has a union type, the compiler cannot assume which specific type it currently holds.

Before performing operations that are only valid for one of its possible types, the program must verify the actual type of the value.

The `is` operator checks whether a value belongs to a specific type.

```sena
function process_value(value: int | string) {
    if value is int {
        print(value + 10)
    } else if value is string {
        print(value.length)
    }
}
```

After a successful type check, the compiler performs **type narrowing**, treating the value as the verified type within the corresponding branch.

This ensures that operations are only performed when they are valid for the value's current type.

## Type Narrowing

Type narrowing reduces a union to a more specific type based on conditions and control flow.

```sena
function describe(value: int | string | bool) {
    if value is int {
        print("Integer: " + value.to_string())
    } else if value is string {
        print("String: " + value)
    } else {
        print("Boolean: " + value.to_string())
    }
}
```

Inside each branch, the compiler knows which type is being used.

The compiler must also account for control flow changes. If a value can be reassigned, its narrowed type must be recalculated whenever necessary.

## Pattern Matching

Union types can also be handled using `match`, allowing every possible type to be handled explicitly.

```sena
function describe(value: int | string | bool): string {
    return match value {
        is int => "Integer",
        is string => "String",
        is bool => "Boolean"
    }
}
```

The `is` pattern checks the type of the value and narrows it within the corresponding branch.

The compiler verifies that all possible types are covered.

If a union contains additional types that are not handled, the match expression must include the missing cases or a wildcard pattern.

```sena
match value {
    is int => print("Integer"),
    is string => print("String"),
    _ => print("Other type")
}
```

This provides exhaustive checking and prevents unhandled cases.

## Nullable Types

Nullable types are a special case of union types.

The `T?` syntax represents a value that can either contain a value of type `T` or `null`.

```sena
let username: string? = "Samuel"
let missing_username: string? = null
```

The following declarations are semantically equivalent:

```sena
let username: string? = null

let username: string | null = null
```

The shorthand `T?` is preferred when a type is combined only with `null`.

Nullable values can be checked using explicit comparisons.

```sena
if username != null {
    print(username.length)
}
```

After the check, the compiler narrows `username` from `string?` to `string` within the branch.

## Type Aliases

Union types can be assigned to type aliases to improve readability and reuse.

```sena
type Identifier = int | string

type InputValue = int | double | string | bool
```

These aliases can be used wherever a type is expected.

```sena
function find_user(id: Identifier): User? {
    // Implementation
}
```

Type aliases do not create new types. They represent the same underlying union and follow the same compatibility rules.

## Type Safety

Union types must preserve static type safety.

The compiler must enforce the following rules:

- A value can only be assigned if its type is compatible with at least one member of the union.
- Operations must be valid for the currently known type.
- Type narrowing must only occur when supported by a valid type check or control flow analysis.
- A narrowed type must not be assumed after a condition that does not guarantee it.
- Match expressions must handle every possible union member or provide a wildcard pattern.
- Implicit conversions must not bypass union type restrictions.

Invalid operations must produce compile-time errors whenever they can be detected statically.

```sena
let value: int | string = "Hello"

value + 10 // Compile-time error
```

The compiler cannot safely perform this operation because `value` may contain a `string`.

A type check is required before using operations specific to `int`.

## Operator Context

The `|` operator has different meanings depending on its syntactic context.

In type annotations, it represents a union between types.

In expressions, it represents the bitwise OR operation.

```sena
// Union type
let value: int | string

// Bitwise OR
let flags = READ | WRITE
```

The compiler distinguishes these uses during parsing and semantic analysis.

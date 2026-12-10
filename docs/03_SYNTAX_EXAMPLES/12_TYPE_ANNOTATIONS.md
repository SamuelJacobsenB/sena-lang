# TYPE ANNOTATIONS

## Overview

Type annotations allow developers to explicitly specify the type of variables, parameters, function returns, and other declarations.

SENA uses the colon (`:`) to separate an identifier from its type.

Although SENA supports static type inference, explicit annotations provide greater control, improve readability, and help communicate the intended structure of data.

Example:

```sena
let name: string = "SENA"
let age: int = 18
let is_active: bool = true
```

Type annotations are optional when the compiler can reliably infer the type.

## Variable Annotations

Variables declared with `let`, `var`, and `const` can include explicit type annotations.

```sena
let name: string = "Samuel"
var age: int = 18
const MAX_SIZE: usize = 1024
```

The assigned value must be compatible with the declared type.

An explicit annotation determines the variable's type and prevents incompatible assignments.

```sena
var counter: int = 10

counter = 20       // Valid
counter = "twenty" // Compile-time error
```

Type annotations do not change the mutability rules of variable declarations.

## Function Annotations

Function parameters must have explicit type annotations.

The return type is declared after the parameter list using a colon.

Example:

```sena
function calculate_total(price: double, quantity: int): double {
    return price * quantity
}
```

The compiler verifies that arguments and return expressions are compatible with their declared types.

Return type annotations may be omitted when the compiler can reliably infer the function's return type.

```sena
function calculate_area(width: double, height: double) {
    return width * height
}
```

In this example, the compiler infers `double` as the return type.

## Collection Annotations

Collections can include explicit annotations to define their element types and, when applicable, their structural properties.

Example:

```sena
let numbers: array<int, 3> = [1, 2, 3]
let names: list<string> = ["Alice", "Bob"]
```

The compiler verifies that all elements are compatible with the declared element type.

Explicit annotations are particularly useful when a collection is initially empty.

```sena
let users: list<User> = []
```

Without an explicit annotation or another source of contextual type information, the compiler may be unable to determine the element type.

## Nullable Type Annotations

Nullable types use the question mark (`?`) suffix.

This indicates that a value may contain either the declared type or `null`.

Example:

```sena
let username: string? = "Samuel"
let missing_username: string? = null
let age: int? = 18
```

A nullable type must be checked before being used as its non-nullable underlying type.

```sena
if username != null {
    print(username)
}
```

The compiler can narrow the type within the corresponding scope after a successful null check.

## Generic Type Annotations

Generic types use angle brackets (`<>`) to specify their type parameters.

Example:

```sena
let response: result<User, DatabaseError>
let identifiers: list<uuid>
```

Generic functions can also declare explicit type arguments when inference is insufficient.

```sena
let users = collection.create<User>()
```

The compiler verifies that the provided type arguments satisfy the generic declaration's constraints.

## Type Annotations and Inference

Explicit annotations and type inference work together.

When an annotation is provided, it establishes the expected type for the expression.

When no annotation is provided, the compiler attempts to infer the type from the available information.

Example:

```sena
let explicit_age: int = 18
let inferred_age = 18
```

Both variables have the same type.

Explicit annotations should be used when they improve clarity, establish an API contract, or resolve ambiguity.

## Type Compatibility

An expression assigned to an explicitly annotated variable must be compatible with its declared type.

SENA does not allow arbitrary implicit conversions between incompatible types.

Example:

```sena
let age: int = 18
let population: long = 1000000
```

Although both values represent integers, `int` and `long` have different underlying types.

Conversions between them must follow the language's numeric conversion rules.

## Type Safety

Type annotations are checked at compile time.

The compiler must reject declarations and expressions that violate the declared types or the language's type compatibility rules.

Explicit annotations cannot bypass type safety, ownership rules, or other language constraints.

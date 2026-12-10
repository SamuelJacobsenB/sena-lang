# VARIABLES

## Main Structure

SENA provides three declaration keywords: `var`, `let`, and `const`.

```sena
var identifier: type = value
let identifier: type = value
const identifier: type = value
```

SENA supports type inference in `var`, `let` and `const` declarations, allowing the compiler to determine the variable's type from its assigned value.

```sena
var identifier = value
let identifier = value
const identifier = value
```

Type annotations are required when the compiler cannot reliably infer the type or when an explicit type is needed.

## var

The `var` keyword declares a mutable variable. Its value can be reassigned after initialization.

```sena
var age: i32 = 18

age = 19
```

Type inference is also supported.

```sena
var counter = 0
counter = 10
```

A variable cannot be reassigned to a value of an incompatible type.

## let

The `let` keyword declares an immutable variable. Once initialized, its binding cannot be reassigned.

```sena
let name: string = "SENA"
```

Type inference is supported.

```sena
let username = "Samuel"
```

Immutability prevents reassignment of the binding, but does not necessarily imply that the value itself is deeply immutable.

## const

The `const` keyword declares a compile-time constant. Its value must be known and evaluable during compilation.

```sena
const MAX_SIZE: usize = 1024
const PI: f64 = 3.14159
```

Type inference is supported.

```sena
const PI = 3.14159
```

Constants cannot be reassigned or modified after declaration.

Type annotations are required for constant declarations.

## Initialization

Variables and constants must be initialized before their values can be accessed.

```sena
var score: i32 = 0
let username: string = "SENA"
const MAX_ATTEMPTS: u8 = 5
```

The compiler must prevent the use of uninitialized variables and constants.

## Naming Conventions

Variable and constant names should follow consistent naming conventions.

- Variables should use `snake_case`.
- Constants should use `SCREAMING_SNAKE_CASE`.
- Identifiers must follow the language's naming rules and cannot conflict with reserved keywords.
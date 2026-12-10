# TYPE ALIASES

## Overview

Type aliases allow developers to create alternative names for existing types.

They improve readability, reduce repetition, and make complex type declarations easier to understand.

In SENA, type aliases do not create new types. An alias and its original type are completely interchangeable and share the same representation, behavior, and compatibility rules.

## Declaration

Type aliases are declared using the `type` keyword, followed by the alias name and the original type.

```sena
type UserId = uuid
type Username = string
type Age = u8
```

Once declared, an alias can be used wherever its original type is expected.

```sena
let user_id: UserId = uuid.generate()
let username: Username = "Samuel"
let age: Age = 18
```

The compiler treats these declarations as their corresponding original types.

## Complex Type Aliases

Aliases can also represent complex types, including collections, tuples, nullable types, and generic types.

```sena
type UserList = list<User>
type Coordinates = (f64, f64)
type OptionalUsername = string?
type ApiResponse = result<User, ApiError>
```

This allows developers to simplify frequently used type declarations.

Example:

```sena
function get_users(): UserList {
    // Implementation
}
```

## Generic Type Aliases

Type aliases can declare generic parameters to represent reusable type structures.

```sena
type Pair<T> = (T, T)
type Dictionary<K, V> = map<K, V>
type ApiResult<T> = result<T, ApiError>
```

Generic parameters are specified inside angle brackets (`<>`).

Example:

```sena
let coordinates: Pair<f64> = (10.5, 20.5)
let response: ApiResult<User>
```

The compiler resolves the alias by substituting its generic parameters into the original type.

## Visibility

Type aliases follow the same visibility rules as other declarations.

They are private by default and can be exported using the `public` modifier.

```sena
public type UserId = uuid
```

Public aliases can be imported and used by other modules.

## Built-in Type Aliases

SENA also provides predefined aliases for commonly used primitive types.

Examples include:

| Alias | Original Type |
|---|---|
| `int` | `i32` |
| `uint` | `u32` |
| `long` | `i64` |
| `ulong` | `u64` |
| `float` | `f32` |
| `double` | `f64` |
| `byte` | `u8` |

These aliases are available throughout the language and do not require explicit declarations or imports.

## Type Safety

Type aliases do not introduce distinct types.

For example:

```sena
type UserId = uuid

let first_id: UserId = uuid.generate()
let second_id: uuid = first_id
```

Both declarations refer to the same underlying type.

When stronger type separation is required, developers should use distinct type declarations rather than aliases.

The compiler must preserve the original type's safety rules and restrictions when resolving aliases.

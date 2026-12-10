# GENERICS

## Overview

Generics allow types, functions, and data structures to operate with different data types without requiring separate implementations for each one.

They provide reusability while preserving static type safety.

Generic parameters are declared using angle brackets (`<>`) and are represented by identifiers, conventionally single uppercase letters such as `T`, `U`, and `E`.

```sena
struct Box<T> {
    value: T
}
```

The type parameter `T` represents a type that will be specified when the generic type is used.

## Generic Types

Generic types accept one or more type parameters, allowing the same structure to represent different data types.

```sena
struct Box<T> {
    value: T
}
```

The generic type can be instantiated with different concrete types.

```sena
let integer_box: Box<int> = Box { value: 42 }

let string_box: Box<string> = Box { value: "Hello" }
```

The compiler verifies that the assigned values match the specified type parameters.

## Multiple Generic Parameters

A generic type can declare multiple parameters.

```sena
struct Pair<T, U> {
    first: T,
    second: U
}
```

Each parameter represents an independent type.

```sena
let pair: Pair<int, string> = Pair {
    first: 10,
    second: "SENA"
}
```

Generic parameters can also represent the same type.

```sena
let coordinates: Pair<double, double> = Pair {
    first: 10.5,
    second: 20.3
}
```

## Generic Functions

Functions can declare their own generic parameters, allowing them to operate with different types.

```sena
function identity<T>(value: T): T {
    return value
}
```

The function accepts a value of type `T` and returns a value of the same type.

Generic parameters can be inferred from function arguments.

```sena
let number = identity(42)
let name = identity("SENA")
```

The compiler infers `T` as `int` and `string`, respectively.

Generic arguments can also be specified explicitly.

```sena
let number = identity<int>(42)
```

## Multiple Generic Parameters in Functions

Functions can declare multiple generic parameters.

```sena
function create_pair<T, U>(first: T, second: U): Pair<T, U> {
    return Pair {
        first: first,
        second: second
    }
}
```

The compiler can infer each parameter independently.

```sena
let user = create_pair("Samuel", 18)
```

In this example, `T` is inferred as `string` and `U` as `int`.

## Generic Constraints

Generic constraints restrict which types can be used as generic parameters.

They are declared using `:` after the generic parameter, followed by the required trait or interface.

```sena
function compare<T: Equatable>(a: T, b: T): bool {
    return a == b
}
```

In this example, `T` must implement `Equatable`, ensuring that values of this type support equality comparisons.

A generic parameter can also require multiple constraints using `+`.

```sena
function process<T: Equatable + Comparable>(value: T) {
    // Implementation
}
```

This requires `T` to implement both `Equatable` and `Comparable`.

Generic constraints ensure that functions and structures only use operations supported by their declared types.

## Generic Methods

Methods can use the generic parameters declared by their associated type.

```sena
struct Container<T> {
    value: T
}

impl<T> Container<T> {
    function get(): T {
        return self.value
    }
}
```

Methods can also declare additional generic parameters independently.

```sena
impl<T> Container<T> {
    function pair_with<U>(value: U): Pair<T, U> {
        return Pair {
            first: self.value,
            second: value
        }
    }
}
```

The method uses `T` from `Container<T>` and introduces `U` as an additional parameter.

## Generic Collections

Generics are fundamental to reusable data structures and collections.

```sena
let numbers: list<int> = [10, 20, 30]

let names: list<string> = ["Samuel", "Lucas"]

let users: list<User> = []
```

The same collection implementation can work with different element types while preserving type safety.

Other native generic types can follow the same principle.

```sena
let response: result<User, DatabaseError>

let coordinates: Pair<double, double>

let identifiers: array<uuid, 3>
```

## Generic Type Aliases

Type aliases can also declare generic parameters.

```sena
type Pair<T, U> = (T, U)

type ApiResult<T> = result<T, ApiError>

type Dictionary<K, V> = map<K, V>
```

These aliases can be used wherever their corresponding types are expected.

```sena
let coordinates: Pair<double, double>

let response: ApiResult<User>
```

Generic aliases do not create new types. They represent the underlying types with reusable names.

## Generic Inference

The compiler can infer generic parameters from function arguments, expected return types, and surrounding type information.

```sena
function first<T>(values: list<T>): T? {
    if values.length == 0 {
        return null
    }

    return values[0]
}
```

Usage:

```sena
let numbers = [10, 20, 30]

let value = first(numbers)
```

The compiler infers `T` as `int` from the collection argument.

When a generic parameter cannot be inferred unambiguously, an explicit type argument must be provided.

```sena
let value = identity<int>(42)
```

Generic inference must never bypass static type checking or introduce ambiguous type conversions.

## Type Safety

Generic types and functions must preserve the language's static type guarantees.

The compiler must enforce the following rules:

- Every generic parameter must be resolved to a valid type when the generic declaration is instantiated.
- Values must match their corresponding generic parameter types.
- Generic functions must only use operations supported by their declared constraints.
- Generic arguments must follow the declared parameter order.
- Incompatible generic arguments must produce compile-time errors.
- Type inference must produce an unambiguous result or require explicit annotations.

Generic parameters cannot be used with operations that are not guaranteed to be supported by their types.

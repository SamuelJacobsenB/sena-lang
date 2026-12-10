# ERROR HANDLING

## Main Structure

SENA provides an explicit error handling system designed to make failures predictable, type-safe, and easy to manage.

The language uses three primary mechanisms:

- `result<T, E>` represents operations that may succeed or fail.
- `fail` immediately returns an error from the current function.
- `?` propagates errors to the calling function.

The `match` expression can be used to explicitly handle different outcomes.

This approach avoids relying on traditional exception handling as the primary error management mechanism.

## Result Type

The `result<T, E>` type is a native generic type provided by SENA.

It represents one of two possible outcomes:

- `Ok(value)` represents a successful operation containing a value of type `T`.
- `Err(error)` represents a failed operation containing an error of type `E`.

The type is integrated into the language and does not require developers to declare or implement it.

```sena
function divide(a: f64, b: f64): result<f64, MathError> {
    if b == 0.0 {
        fail MathError.DivisionByZero
    }

    return a / b
}
```

The compiler automatically interprets normal return values as successful results and wraps them in `Ok`.

Errors are represented through the `fail` keyword or an explicitly returned `Err` value.

## Success Returns

Functions returning `result<T, E>` do not require developers to explicitly wrap successful values in `Ok`.

A normal return statement automatically represents a successful result.

```sena
function calculate_total(price: f64, quantity: u32): result<f64, CalculationError> {
    return price * quantity
}
```

The compiler interprets the return value as `Ok(price * quantity)`.

Explicit `Ok` construction may also be supported when necessary.

## Fail

The `fail` keyword immediately terminates the current function and returns an error.

It provides a concise way to represent unsuccessful operations without explicitly constructing an `Err` value.

```sena
function validate_age(age: u8): result<u8, ValidationError> {
    if age < 18 {
        fail ValidationError.Underage
    }

    return age
}
```

The error provided to `fail` must be compatible with the error type declared in the function's return type.

The compiler must prevent `fail` from being used when the current function cannot return a compatible error.

## Error Propagation

SENA provides the `?` operator to propagate errors without requiring explicit handling at every function call.

When applied to a `result<T, E>` value:

- If the result is `Ok`, the operator extracts its contained value and continues execution.
- If the result is `Err`, the current function immediately returns the error.

```sena
function create_user(name: string, age: u8): result<User, UserError> {
    let validated_age = validate_age(age)?
    let user = database.insert_user(name, validated_age)?

    return user
}
```

The compiler must ensure that propagated errors are compatible with the error type declared by the calling function.

Error conversions may be supported through explicit and deterministic conversion rules.

The `?` operator does not implicitly propagate `null` values. It is reserved for error propagation from `result<T, E>`.

## Error Handling with Match

The `match` expression allows developers to handle successful results and errors explicitly.

```sena
let response = create_user("Samuel", 18)

match response {
    Ok(user) => print(user.name),
    Err(error) => print(error)
}
```

Each branch handles a different possible outcome.

The compiler must ensure that all possible result variants are handled when exhaustive matching is required.

`match` is not exclusive to error handling. It is a general pattern matching construct that also supports enums, structs, tuples, and other compatible patterns.

## Result Methods

The native `result<T, E>` type provides methods for inspecting, transforming, and composing results.

The standard library may provide methods such as:

| Method | Description |
|---|---|
| `is_ok()` | Returns whether the result represents success. |
| `is_err()` | Returns whether the result represents an error. |
| `unwrap()` | Extracts the successful value or triggers a panic if the result is an error. |
| `unwrap_or(value)` | Extracts the successful value or returns an alternative value. |
| `map(function)` | Transforms the successful value while preserving errors. |
| `map_err(function)` | Transforms the error while preserving successful values. |
| `and_then(function)` | Chains another operation that returns a result. |

Example:

```sena
let calculation = divide(10.0, 2.0)

let doubled = calculation.map(value => value * 2.0)
let value = calculation.unwrap_or(0.0)
```

These methods provide additional flexibility without replacing explicit error propagation or pattern matching.

Methods that may trigger a panic, such as `unwrap()`, should be used carefully.

## Optional Values

Optional values are represented using the `?` suffix in type declarations.

A type such as `string?` represents a value that can contain either a string or `null`.

```sena
let username: string? = null
let age: u8? = 18
```

Optional values represent the possible absence of a value, rather than an operational error.

The recommended way to check for their presence is through conditional statements.

```sena
if username == null {
    print("Username not found")
} else {
    print(username)
}
```

The compiler should support type narrowing, allowing an optional value to be treated as its non-nullable type after a successful null check.

Optional values and result values are distinct concepts and must follow separate handling rules.

## Custom Error Types

Developers can define custom error types using enums or other supported data structures.

```sena
enum ValidationError {
    Underage,
    InvalidEmail,
    MissingName
}
```

Custom error types allow functions to communicate specific failure conditions.

Error types should provide enough information for calling code to determine how each failure should be handled.

## Async Error Handling

Asynchronous functions use the same error handling mechanisms as regular functions.

The `await` expression waits for an asynchronous operation, while the `?` operator propagates errors returned by that operation.

```sena
async function fetch_user(id: uuid): result<User, NetworkError> {
    let response = await http.get("/users/" + id)?
    let user = response.parse<User>()?

    return user
}
```

Asynchronous operations must preserve the same error compatibility and propagation rules as synchronous functions.

## Panic

SENA provides `panic` for unrecoverable situations in which normal program execution cannot safely continue.

```sena
panic("Unrecoverable internal error")
```

Panic should not be used for expected operational failures, such as invalid input, missing files, or network errors.

These situations should be represented through `result<T, E>`.

The exact behavior of panic, including stack unwinding and process termination, will be defined in the Runtime specification.

## Error Handling Safety

SENA must ensure that:

- Errors are represented through explicit and well-defined types.
- Successful returns and error returns follow consistent type rules.
- Propagated errors are compatible with the calling function's declared error type.
- Errors cannot be silently discarded through implicit conversions.
- Optional values and error results remain distinct concepts.
- Error conversions follow deterministic rules.
- Unrecoverable failures are handled separately from expected operational errors.
- Asynchronous and synchronous functions follow consistent error handling semantics.

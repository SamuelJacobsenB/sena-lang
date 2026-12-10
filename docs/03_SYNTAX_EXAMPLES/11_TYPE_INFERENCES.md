# SPECIAL TYPES

## Unit Type

The `unit` type represents the absence of a meaningful value.

It is used when an operation completes normally but does not produce any meaningful data to return.

Example:

```sena
function print_message(): unit {
    print("Hello, SENA!")
}
```

The function executes successfully and completes normally, but it does not return a meaningful value.

The `unit` type has exactly one possible value, also represented by `unit`.

It can also be used in generic types when an operation may succeed without producing data.

Example:

```sena
result<unit, DatabaseError>
```

This represents an operation that either succeeds without returning meaningful data or fails with a `DatabaseError`.

A function whose return type is omitted may be inferred to return `unit` when it does not produce another value.

## Never Type

The `never` type represents expressions that never complete normally and therefore never produce a value.

It is used for operations that prevent normal execution from continuing, such as terminating the program, triggering a panic, or entering an infinite loop.

Example:

```sena
function terminate(message: string): never {
    panic(message)
}
```

Another example:

```sena
function wait_forever(): never {
    loop {
        // Never terminates
    }
}
```

Expressions of type `never` can be used in places where any other type is expected because they never produce a value that could violate the expected type.

The `never` type is particularly important for control flow analysis, return type checking, and type inference.

## Null Value

The `null` value represents the absence of a value in an optional type.

It is not a separate return type like `unit` or `never`. Instead, it is a value that can be assigned to nullable types, declared using the `?` suffix.

Example:

```sena
let username: string? = null
let age: i32? = 18
```

A nullable value can be checked using an equality comparison:

```sena
if username == null {
    print("Username is missing")
}
```

After checking that a nullable value is not `null`, the compiler can safely treat it as its underlying non-nullable type within the corresponding scope.

## Comparison

Although `unit`, `never`, and `null` are related to the absence of values, they represent different concepts.

| Concept | Meaning |
|---|---|
| `unit` | An operation completes normally without producing meaningful data. |
| `never` | An operation never completes normally or produces a value. |
| `null` | An optional value is absent. |

These concepts serve different purposes and must not be interchangeable.

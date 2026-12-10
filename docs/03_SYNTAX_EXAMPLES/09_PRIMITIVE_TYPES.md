# PRIMITIVE TYPES

Primitive types are the fundamental building blocks of the SENA type system. They represent basic values such as numbers, characters, boolean states, and text.

SENA provides built-in primitive types with well-defined behavior and predictable memory representation. Some types also have aliases to provide both convenient and explicit ways of declaring values.

## Boolean Type

The `bool` type represents a logical value.

It has two possible values:

```sena
true
false
```

Example:

```sena
let is_active: bool = true
let has_permission: bool = false
```

Boolean values are used in conditional statements, logical expressions, and other operations that require a true or false result.

SENA does not implicitly convert other types into boolean values.

## Integer Types

Integer types represent whole numbers without fractional components.

SENA provides signed and unsigned integers with fixed bit widths, as well as conventional aliases for commonly used integer types.

### Signed Integers

Signed integers support both positive and negative values.

| Type | Alias | Size | Range |
|---|---|---:|---|
| `i8` | — | 8 bits | -2⁷ to 2⁷ - 1 |
| `i16` | — | 16 bits | -2¹⁵ to 2¹⁵ - 1 |
| `i32` | `int` | 32 bits | -2³¹ to 2³¹ - 1 |
| `i64` | `long` | 64 bits | -2⁶³ to 2⁶³ - 1 |
| `i128` | — | 128 bits | -2¹²⁷ to 2¹²⁷ - 1 |

### Unsigned Integers

Unsigned integers represent non-negative whole numbers.

| Type | Alias | Size | Range |
|---|---|---:|---|
| `u8` | `byte` | 8 bits | 0 to 2⁸ - 1 |
| `u16` | — | 16 bits | 0 to 2¹⁶ - 1 |
| `u32` | `uint` | 32 bits | 0 to 2³² - 1 |
| `u64` | `ulong` | 64 bits | 0 to 2⁶⁴ - 1 |
| `u128` | — | 128 bits | 0 to 2¹²⁸ - 1 |

Aliases represent exactly the same types as their corresponding integer types. They do not introduce separate types or require conversions.

Example:

```sena
let age: int = 18
let population: long = 8_000_000_000
let temperature: i16 = -10
let identifier: u128 = 123456789
let buffer: array<byte, 1024> = [...]
```

Integer literals can use underscores to improve readability. Underscores do not affect the represented value.

Integer operations must follow the language's overflow and underflow rules, which are defined by the arithmetic safety model.

## Floating-Point Types

Floating-point types represent numbers with fractional components.

SENA provides two floating-point types, each with a conventional alias.

| Type | Alias | Size | Precision |
|---|---|---:|---|
| `f32` | `float` | 32 bits | Approximately 6–9 decimal digits |
| `f64` | `double` | 64 bits | Approximately 15–17 decimal digits |

Example:

```sena
let temperature: float = 36.5
let price: double = 19.99
let pi: f64 = 3.141592653589793
```

Floating-point values follow the IEEE 754 standard.

They support special values such as positive infinity, negative infinity, and NaN (Not a Number).

Floating-point arithmetic may introduce rounding errors. Therefore, these types should not be used when exact decimal arithmetic is required.

## Pointer-Sized Integer Types

SENA provides two integer types whose sizes depend on the target architecture:

- `isize`: A signed integer with the same width as the target architecture's pointer size.
- `usize`: An unsigned integer with the same width as the target architecture's pointer size.

On a 32-bit target, these types are 32 bits wide. On a 64-bit target, they are 64 bits wide.

Example:

```sena
let index: usize = 10
let offset: isize = -4
```

These types are primarily intended for indexing, collection sizes, memory offsets, and operations involving memory addresses.

## Character Type

The `char` type represents a single Unicode scalar value.

It supports Unicode characters independently of their UTF-8 encoded byte length.

Example:

```sena
let letter: char = 'A'
let symbol: char = '€'
let emoji: char = '🚀'
```

Character literals use single quotation marks.

A `char` represents exactly one Unicode scalar value, not necessarily one byte or one visually perceived character.

## String Type

The `string` type represents a sequence of UTF-8 encoded text.

Example:

```sena
let language: string = "SENA"
let message: string = "Hello, World!"
```

String literals use double quotation marks.

Strings support Unicode text and provide operations such as concatenation, comparison, and length inspection.

Example:

```sena
let first_name: string = "John"
let last_name: string = "Smith"

let full_name = first_name + " " + last_name
```

Strings are intended for text manipulation, while `array<byte>` and related binary structures are intended for arbitrary binary data.

The exact ownership, mutability, and memory representation of strings are defined by the memory and safety model.

## Special Types

SENA provides two additional built-in types with special roles in the type system.

### Unit Type

The `unit` type represents the absence of a meaningful value.

It is used when an operation completes normally but does not produce any meaningful data to return.

Example:

```sena
function print_message(): unit {
    print("Hello, SENA!")
}
```

The function executes successfully and completes normally, but it does not return a meaningful value.

The `unit` type has exactly one possible value, also represented as `unit`.

It can also be used in generic types when an operation may succeed without producing data.

Example:

```sena
result<unit, DatabaseError>
```

This represents an operation that either succeeds without returning meaningful data or fails with a `DatabaseError`.

A function whose return type is omitted may be inferred to return `unit` when it does not produce another value.

### Never Type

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

## Type Aliases

Type aliases provide alternative names for existing types without introducing new types.

SENA uses aliases to make common declarations more readable while preserving explicit control over memory representation and numeric precision.

For example:

```sena
int == i32
uint == u32
long == i64
ulong == u64
float == f32
double == f64
byte == u8
```

Aliases are fully interchangeable with their corresponding original types. They have identical behavior, representation, and compatibility rules.

## Type Summary

| Category | Types and aliases |
|---|---|
| Boolean | `bool` |
| Signed integers | `i8`, `i16`, `i32` (`int`), `i64` (`long`), `i128` |
| Unsigned integers | `u8` (`byte`), `u16`, `u32` (`uint`), `u64` (`ulong`), `u128` |
| Floating-point | `f32` (`float`), `f64` (`double`) |
| Pointer-sized integers | `isize`, `usize` |
| Characters | `char` |
| Text | `string` |
| Special types | `unit`, `never` |

All primitive types and their built-in aliases are provided by the language and do not require external packages.

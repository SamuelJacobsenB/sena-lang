# OPERATORS AND EXPRESSIONS

## Main Structure

SENA provides a set of operators and expressions for performing calculations, comparing values, manipulating data, and controlling program logic.

Operators follow consistent rules for precedence, associativity, and type compatibility.

Expressions can be used to calculate values, assign variables, evaluate conditions, and provide arguments to functions.

## Arithmetic Operators

Arithmetic operators perform mathematical operations on numeric values.

| Operator | Description | Example |
|---|---|---|
| `+` | Addition | `a + b` |
| `-` | Subtraction | `a - b` |
| `*` | Multiplication | `a * b` |
| `/` | Division | `a / b` |
| `%` | Remainder | `a % b` |
| `**` | Exponentiation | `a ** b` |

```sena
let sum = 10 + 5
let difference = 10 - 5
let product = 10 * 5
let quotient = 10 / 5
let remainder = 10 % 3
let power = 2 ** 3
```

Arithmetic operations must follow the numeric type compatibility rules.

The behavior of operations involving integer overflow, division by zero, and numeric conversions will be defined in the Type System specification.

## Comparison Operators

Comparison operators evaluate relationships between two values and return a `bool`.

| Operator | Description |
|---|---|
| `==` | Equal to |
| `!=` | Not equal to |
| `<` | Less than |
| `>` | Greater than |
| `<=` | Less than or equal to |
| `>=` | Greater than or equal to |

```sena
let is_equal = 10 == 10
let is_different = 10 != 5
let is_greater = 10 > 5
let is_less = 5 < 10
let is_at_least = 10 >= 10
let is_at_most = 5 <= 10
```

Comparison operators must only be applied to compatible types that support the corresponding comparison.

## Logical Operators

Logical operators combine or negate boolean expressions.

| Operator | Description |
|---|---|
| `&&` | Logical AND |
| `\|\|` | Logical OR |
| `!` | Logical NOT |

```sena
let is_valid = true
let is_active = false

let result = is_valid && is_active
let alternative = is_valid || is_active
let inverted = !is_valid
```

Logical operators require boolean operands and always produce a boolean result.

### Short-Circuit Evaluation

SENA uses short-circuit evaluation for logical AND and OR operations.

- `&&` does not evaluate its right operand when the left operand is `false`.
- `||` does not evaluate its right operand when the left operand is `true`.

```sena
if user != null && user.is_active {
    print("Active user")
}
```

The right operand is evaluated only when necessary to determine the final result.

## Assignment Operators

The assignment operator `=` assigns a value to a mutable variable.

```sena
var age = 18
age = 19
```

Assignment is only permitted when the target is mutable and the assigned value is compatible with its declared type.

Immutable bindings declared with `let` and compile-time constants declared with `const` cannot be reassigned.

## Compound Assignment Operators

Compound assignment operators combine an arithmetic or bitwise operation with assignment.

| Operator | Equivalent Operation |
|---|---|
| `+=` | `a = a + b` |
| `-=` | `a = a - b` |
| `*=` | `a = a * b` |
| `/=` | `a = a / b` |
| `%=` | `a = a % b` |
| `**=` | `a = a ** b` |

```sena
var counter = 10

counter += 5
counter -= 2
counter *= 2
counter /= 2
```

Compound assignments require a mutable target and compatible operand types.

The compiler must ensure that compound assignments preserve the safety rules of the underlying operation.

## Bitwise Operators

Bitwise operators perform operations directly on the individual bits of integer values.

| Operator | Description |
|---|---|
| `&` | Bitwise AND |
| `\|` | Bitwise OR |
| `^` | Bitwise XOR |
| `~` | Bitwise NOT |
| `<<` | Left shift |
| `>>` | Right shift |

```sena
let a: u8 = 12
let b: u8 = 10

let and_result = a & b
let or_result = a | b
let xor_result = a ^ b
let not_result = ~a
let left_shift = a << 1
let right_shift = a >> 1
```

Bitwise operators are restricted to compatible integer types.

Shift operations must follow the rules defined for integer widths and signedness.

## Unary Operators

Unary operators operate on a single operand.

| Operator | Description |
|---|---|
| `-` | Numeric negation |
| `!` | Logical negation |
| `~` | Bitwise negation |
| `&` | Immutable reference |
| `&mut` | Mutable reference |

```sena
let value = 10
let negative = -value

let enabled = true
let disabled = !enabled
```

Reference operators follow SENA's ownership and borrowing rules.

## Null Operators

SENA uses `null` to represent the absence of a value in nullable types.

The `==` and `!=` operators can be used to check whether an optional value is null.

```sena
let username: string? = null

if username == null {
    print("Username not found")
}
```

The compiler must support type narrowing after null checks, allowing nullable values to be treated as non-nullable within the appropriate control flow scope.

No implicit conversion between nullable and non-nullable types is permitted.

## Range Operators

SENA provides range operators for defining sequences of values.

| Operator | Description |
|---|---|
| `..` | Exclusive upper boundary |
| `..=` | Inclusive upper boundary |

```sena
let exclusive = 0..5
let inclusive = 0..=5
```

The exclusive range excludes its upper boundary, while the inclusive range includes it.

Ranges can be used in loops and other operations that support range values.

```sena
for number in 1..=5 {
    print(number)
}
```

Range behavior and supported types will be defined in the Ranges specification.

## Type Compatibility

Operators must follow SENA's static type system.

Operands must have compatible types for the requested operation.

```sena
let number: i32 = 10
let decimal: f64 = 5.5

// Numeric conversion must follow explicit compatibility rules.
```

SENA should avoid ambiguous implicit conversions, particularly between numeric types with different widths or signedness.

The compiler must detect incompatible operations before execution whenever possible.

## Operator Precedence

Operators follow a defined precedence hierarchy that determines the order in which expressions are evaluated.

For example:

```sena
let result = 10 + 5 * 2
```

Multiplication is evaluated before addition.

Parentheses can be used to explicitly control evaluation order.

```sena
let result = (10 + 5) * 2
```

The complete operator precedence table must be defined as part of the language grammar.

## Operator Associativity

When multiple operators of the same precedence appear in an expression, associativity determines their evaluation grouping.

For example, subtraction is left-associative:

```sena
let result = 20 - 5 - 3
```

This is evaluated as:

```sena
let result = (20 - 5) - 3
```

Assignment operators should be right-associative if chained assignment is supported.

Exponentiation should be evaluated according to its defined associativity rules.

## Expression Evaluation

Expressions produce values and can be composed to create more complex operations.

```sena
let total = (price * quantity) + tax
```

Expressions can appear in variable declarations, function arguments, return statements, conditional statements, and other contexts that accept values.

SENA must define evaluation order consistently, ensuring that expressions with side effects behave predictably.

## Expression Safety

SENA must ensure that:

- Operators are applied only to compatible types.
- Boolean expressions always evaluate to `bool`.
- Logical AND and OR follow short-circuit evaluation.
- Mutable assignments respect binding mutability.
- Reference operations follow ownership and borrowing rules.
- Nullable values are checked before being used as non-nullable values.
- Arithmetic operations follow defined overflow and division rules.
- Expression evaluation follows deterministic language semantics.

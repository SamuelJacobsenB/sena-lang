# CONDITIONAL STATEMENTS

## If Statement

The `if` statement executes a block of code when its condition evaluates to `true`.

```sena
if condition {
    // Executed when the condition is true
}
```

Conditions must evaluate to the `bool` type. SENA does not implicitly convert other types into boolean values.

```sena
let age = 18

if age >= 18 {
    print("Adult")
}
```

## Else If Statement

The `else if` statement allows additional conditions to be evaluated when previous conditions are false.

```sena
if condition_a {
    // First condition
} else if condition_b {
    // Second condition
} else if condition_c {
    // Third condition
}
```

Conditions are evaluated sequentially. Once a condition evaluates to `true`, its corresponding block is executed and the remaining conditions are skipped.

## Else Statement

The `else` statement defines a block that executes when none of the preceding conditions evaluate to `true`.

```sena
if condition {
    // Executed when true
} else {
    // Executed when false
}
```

The `else` statement is optional.

## Nested Conditionals

Conditional statements can be nested within other conditional blocks.

```sena
if user.is_authenticated {
    if user.is_admin {
        print("Administrator")
    } else {
        print("Regular user")
    }
} else {
    print("Authentication required")
}
```

Each conditional statement is evaluated independently according to its own condition.

## Conditional Expressions

Conditional statements can also be used as expressions, allowing their resulting values to be assigned to variables or returned from functions.

```sena
let status = if age >= 18 {
    "Adult"
} else {
    "Minor"
}
```

All branches of a conditional expression must produce compatible types.

When an `else` branch is omitted, the expression must produce the `unit` type when the condition is false.

```sena
let result = if is_valid {
    process_data()
}
```

The compiler must ensure that conditional expressions have a well-defined resulting type.

## Scope

Variables declared inside a conditional block are limited to that block's scope.

```sena
if condition {
    let message = "Hello"
    print(message)
}

// message is not accessible here
```

Variables declared outside a conditional block remain accessible within its nested scopes, subject to SENA's ownership and borrowing rules.
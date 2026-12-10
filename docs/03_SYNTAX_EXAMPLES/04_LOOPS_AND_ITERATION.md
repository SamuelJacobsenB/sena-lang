# LOOPS AND ITERATION

## While Loop

The `while` loop repeatedly executes a block of code as long as its condition evaluates to `true`.

```sena
while condition {
    // Loop body
}
```

The condition is evaluated before each iteration. If it evaluates to `false`, the loop terminates without executing its body.

```sena
var counter = 0

while counter < 5 {
    print(counter)
    counter += 1
}
```

Conditions must evaluate to the `bool` type.

## For Loop

The `for` loop iterates over the elements of an iterable value, such as arrays, lists, ranges, and other types that support iteration.

```sena
for item in collection {
    // Loop body
}
```

Each iteration provides the next element to the loop variable.

```sena
let numbers: array<i32, 5> = [1, 2, 3, 4, 5]

for number in numbers {
    print(number)
}
```

Dynamic lists can also be iterated over.

```sena
let names: list<string> = ["Ana", "Pedro", "Maria"]

for name in names {
    print(name)
}
```

The loop variable is scoped to the loop body and follows SENA's ownership and borrowing rules.

## Range Iteration

The `for` loop can iterate over ranges of values.

```sena
for number in 0..5 {
    print(number)
}
```

SENA supports exclusive and inclusive range boundaries.

The `..` operator defines an exclusive upper boundary, while the `..=` operator defines an inclusive upper boundary.

```sena
for number in 1..=5 {
    print(number)
}
```

The exact range semantics and supported types will be defined in the Ranges specification.

## Loop Expressions

Loops may be used as expressions when they produce a value.

The `loop` construct can return a value through `break`.

```sena
let result = loop {
    if condition {
        break 42
    }
}
```

The resulting type is determined by the values returned through `break`. All value-producing exit paths must produce compatible types.

## Infinite Loop

The `loop` construct repeatedly executes a block indefinitely until explicitly terminated.

```sena
loop {
    // Loop body
}
```

An infinite loop can be interrupted using `break` or another control flow operation that exits the loop.

## Break

The `break` statement immediately terminates the innermost loop.

```sena
for number in 0..10 {
    if number == 5 {
        break
    }

    print(number)
}
```

`break` may also return a value when used in a value-producing loop expression.

## Continue

The `continue` statement skips the remaining instructions in the current iteration and proceeds to the next iteration.

```sena
for number in 0..10 {
    if number % 2 == 0 {
        continue
    }

    print(number)
}
```

## Nested Loops

Loops can be nested within other loops.

```sena
for row in 0..3 {
    for column in 0..3 {
        print(row, column)
    }
}
```

By default, `break` and `continue` affect the innermost loop.

## Loop Scope

Variables declared within a loop body are limited to that scope.

```sena
for number in 0..5 {
    let doubled = number * 2
    print(doubled)
}

// doubled is not accessible here
```

Variables declared outside the loop remain accessible within its body, subject to SENA's ownership and borrowing rules.

## Iteration Safety

Iteration must follow SENA's type safety, ownership, and borrowing rules.

The language must ensure that collection access remains memory-safe and that mutations during iteration follow the borrowing and concurrency rules defined by the language.
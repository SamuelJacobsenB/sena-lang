# FUNCTIONS

## Main Structure

Functions are declared using the `function` keyword, followed by the function name, parameters, optional return type, and body.

```sena
function function_name(parameter: type): return_type {
    // Function body
}
```

Return type annotations are optional when the compiler can reliably infer the return type.

```sena
function sum(a: i32, b: i32) {
    return a + b
}
```

## Parameters

Function parameters must have a name and a type annotation.

```sena
function greet(name: string, age: u8) {
    print("Hello, " + name)
}
```

Each parameter has its own type, and arguments must be compatible with the declared parameter types.

## Return Types

Functions can return values using the `return` keyword.

```sena
function calculate_total(price: f64, quantity: u32): f64 {
    return price * quantity
}
```

Functions that do not return a meaningful value can use the `unit` type or omit the return type when it can be inferred.

## Type Inference

SENA supports return type inference, allowing the compiler to determine the return type from the function body when possible.

```sena
function get_name() {
    return "SENA"
}
```

Explicit return types remain recommended when they improve readability or define an important public interface.

## Default Parameters

Functions may define default parameter values, allowing arguments to be omitted when a default is available.

```sena
function greet(name: string, message: string = "Hello") {
    print(message + ", " + name)
}
```

Default values must follow the language's rules for compile-time evaluation and parameter ordering.

## Named Arguments

SENA may support named arguments, allowing function calls to explicitly identify the parameters receiving each value.

```sena
create_user(
    name = "Samuel",
    age = 18,
    active = true
)
```

Named arguments can improve readability when functions have several parameters of similar types.

## Generic Functions

Functions can define generic type parameters, allowing them to operate with different types while maintaining type safety.

```sena
function identity<T>(value: T): T {
    return value
}
```

Generic constraints may be used to restrict the types accepted by a function.

## Arrow Functions

SENA supports arrow functions, which are anonymous functions that can be assigned to variables, passed as arguments, or returned from other functions.

Arrow functions use the `=>` operator to separate their parameters from their body.

```sena
let multiply = (a: i32, b: i32): i32 => {
    return a * b
}
```

For single-expression bodies, the expression can be returned implicitly without using the `return` keyword or curly braces.

```sena
let sum = (a: i32, b: i32): i32 => a + b
```

Return type annotations may be omitted when the compiler can reliably infer the return type.

```sena
let multiply = (a: i32, b: i32) => a * b
```

## Closures

Closures are arrow functions that capture variables from their surrounding scope.

```sena
let multiplier = 2

let multiply = (value: i32): i32 => value * multiplier
```

Captured variables must follow SENA's ownership and borrowing rules.

The compiler must ensure that captured values remain valid and that mutable access follows the language's memory safety rules.

## Visibility

Functions can have different visibility levels depending on where they are declared.

```sena
public function get_user() {
    // Accessible outside the module
}

private function validate_user() {
    // Accessible only within the declaring scope
}
```

The exact visibility rules will be defined in the Modules and Packages specification.

## Function Overloading

SENA may support function overloading, allowing multiple functions to share the same name when their parameter signatures are different.

```sena
function calculate(value: i32): i32 {
    return value * 2
}

function calculate(value: f64): f64 {
    return value * 2.0
}
```

Overload resolution must be deterministic and should not depend on ambiguous implicit conversions.

## Recursive Functions

Functions can call themselves to perform recursive operations.

```sena
function factorial(n: u32): u64 {
    if n <= 1 {
        return 1
    }

    return n * factorial(n - 1)
}
```

The compiler must ensure that recursive calls follow the function's declared or inferred type rules.

## Async Functions

SENA supports asynchronous functions through the `async` keyword and the `await` expression.

```sena
async function fetch_user(id: uuid): result<User, NetworkError> {
    let response = await http.get("/users/" + id)
    return response.parse<User>()
}
```

Asynchronous functions allow operations to suspend while waiting for external resources without unnecessarily blocking execution.

Arrow functions may also support asynchronous execution through the `async` modifier.

```sena
let fetch_user = async (id: uuid): result<User, NetworkError> => {
    let response = await http.get("/users/" + id)
    return response.parse<User>()
}
```
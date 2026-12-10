# TRAITS

## Overview

Traits define shared behaviors that can be implemented by different types.

They specify a set of methods that a type must provide, allowing different types to expose common functionality without requiring them to share the same structure or implementation.

Traits are also used to define generic constraints, ensuring that generic types support the operations required by a function or structure.

## Trait Declaration

Traits are declared using the `trait` keyword.

```sena
trait Drawable {
    function draw()
}
```

A trait defines the methods that implementing types must provide.

Methods declared without a body represent required implementations.

## Implementing Traits

A type implements a trait using the `impl` keyword.

```sena
struct Circle {
    radius: double
}

impl Drawable for Circle {
    function draw() {
        print("Drawing circle")
    }
}
```

The implementing type must provide all required methods declared by the trait.

The compiler verifies that method names, parameters, and return types match the trait declaration.

## Multiple Trait Implementations

A type can implement multiple traits.

```sena
trait Drawable {
    function draw()
}

trait Resizable {
    function resize(scale: double)
}

struct Rectangle {
    width: double,
    height: double
}

impl Drawable for Rectangle {
    function draw() {
        print("Drawing rectangle")
    }
}

impl Resizable for Rectangle {
    function resize(scale: double) {
        self.width *= scale
        self.height *= scale
    }
}
```

This allows a type to provide different behaviors independently.

## Trait Methods with Return Types

Traits can declare methods with parameters and return types.

```sena
trait Equatable {
    function equals(other: Self): bool
}
```

The `Self` type represents the concrete type implementing the trait.

An implementation must return a boolean indicating whether two values are equal.

```sena
struct User {
    id: uuid
}

impl Equatable for User {
    function equals(other: User): bool {
        return self.id == other.id
    }
}
```

## Default Implementations

Traits can provide default method implementations.

```sena
trait Describable {
    function describe(): string {
        return "An object"
    }
}
```

Types implementing the trait automatically receive the default behavior unless they provide their own implementation.

```sena
struct Product {
    name: string
}

impl Describable for Product {}
```

A type can override a default implementation.

```sena
impl Describable for Product {
    function describe(): string {
        return "Product: " + self.name
    }
}
```

## Generic Constraints

Traits can restrict generic parameters, ensuring that only types implementing the required behavior can be used.

```sena
function compare<T: Equatable>(a: T, b: T): bool {
    return a.equals(b)
}
```

In this example, `T` must implement `Equatable`.

Multiple constraints can be combined using `+`.

```sena
function process<T: Equatable + Comparable>(value: T) {
    // Implementation
}
```

The type must implement both traits.

## Generic Traits

Traits can also declare generic parameters.

```sena
trait Converter<T> {
    function convert(): T
}
```

A type can implement the trait for a specific target type.

```sena
struct User {
    name: string
}

impl Converter<string> for User {
    function convert(): string {
        return self.name
    }
}
```

This allows traits to describe behaviors involving different types.

## Trait Composition

Traits can combine other traits to define more comprehensive requirements.

```sena
trait Printable: Displayable + Serializable {
    function print()
}
```

A type implementing `Printable` must also satisfy the requirements of `Displayable` and `Serializable`.

This allows complex behaviors to be composed from smaller, reusable contracts.

## Type Safety

Traits must preserve static type safety.

The compiler must enforce the following rules:

- A type must implement all required methods declared by a trait.
- Method signatures must match their trait declarations.
- Default implementations can be overridden when the replacement satisfies the original signature.
- Generic constraints must be satisfied by the types used as arguments.
- A type cannot be treated as implementing a trait unless a valid implementation exists.
- Trait composition requires the implementation of all inherited requirements.

Invalid implementations and unsatisfied constraints must produce compile-time errors.

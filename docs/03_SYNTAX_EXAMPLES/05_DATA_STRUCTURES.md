# DATA STRUCTURES

## Structs

Structs define custom data types composed of named fields. Each field has a name and an explicitly declared type.

```sena
struct User {
    id: uuid,
    name: string,
    age: u8,
    active: bool
}
```

Struct instances can be created by providing values for their fields.

```sena
let user = User {
    id: uuid.new(),
    name: "Samuel",
    age: 18,
    active: true
}
```

All required fields must be initialized when creating a struct instance, unless default values or other initialization mechanisms are defined.

## Field Access

Struct fields can be accessed using the dot operator.

```sena
let user_name = user.name
let user_age = user.age
```

Fields can be modified when the struct instance is declared as mutable.

```sena
var user = User {
    id: uuid.new(),
    name: "Samuel",
    age: 18,
    active: true
}

user.age = 19
```

Field accessibility follows the visibility rules defined by the language.

## Struct Methods

Methods are functions associated with a specific type. They provide behavior related to the data represented by that type.

The `impl` construct defines methods and associated declarations for a type.

```sena
struct Rectangle {
    width: f64,
    height: f64
}

impl Rectangle {
    function area(): f64 {
        return self.width * self.height
    }

    function scale(factor: f64) {
        self.width *= factor
        self.height *= factor
    }
}
```

The `self` keyword provides implicit access to the current instance within instance methods. It does not need to be declared as an explicit parameter.

The compiler determines whether an instance method requires immutable or mutable access based on how it uses the instance, following SENA's ownership and borrowing rules.

Methods that consume the instance must explicitly declare ownership of `self`.

Methods can be called using the dot operator.

```sena
let rectangle = Rectangle {
    width: 10.0,
    height: 5.0
}

let area = rectangle.area()
```

## Associated Functions

Associated functions are functions declared within an `impl` block that do not operate on a specific instance.

They do not have implicit access to `self` and are commonly used for constructors and other type-related operations.

```sena
impl Rectangle {
    function new(width: f64, height: f64): Rectangle {
        return Rectangle {
            width: width,
            height: height
        }
    }
}
```

Associated functions are called using the type name.

```sena
let rectangle = Rectangle.new(10.0, 5.0)
```

## Enums

Enums define custom data types with a fixed set of possible variants.

Each variant represents a distinct possible value of the enum.

```sena
enum Status {
    Pending,
    Approved,
    Rejected
}
```

Enum variants can be used to create and compare values.

```sena
let status = Status.Approved

if status == Status.Approved {
    print("Approved")
}
```

Enums can also define variants containing associated data. Each variant can contain values with explicitly declared types.

```sena
enum NetworkResponse {
    Success(string),
    NotFound,
    Error(u16, string)
}
```

Variants containing associated data allow enums to represent different forms of information within a single type.

```sena
let response = NetworkResponse.Success("Data loaded")
```

Enum variants can contain multiple values, including values of different types.

```sena
enum Message {
    Text(string),
    Number(i32),
    Position(f64, f64),
    Empty
}
```

Enums provide a type-safe way to represent a fixed set of alternatives without relying on arbitrary combinations of values.

## Tuples

Tuples group multiple values into a single compound value. Each element can have a different type.

```sena
let user = ("Samuel", 18, true)
```

Tuple types can be explicitly declared.

```sena
let user: (string, u8, bool) = ("Samuel", 18, true)
```

Tuple elements can be accessed using their positional indexes.

```sena
let name = user.0
let age = user.1
let active = user.2
```

Single-element tuples must include a trailing comma to distinguish them from parenthesized expressions.

```sena
let value: (i32,) = (10,)
```

## Arrays

Arrays store multiple elements of the same type and have a fixed size.

Their type includes both the element type and the number of elements.

```sena
let numbers: array<i32, 5> = [1, 2, 3, 4, 5]
```

The declared size must match the number of elements.

Array elements can be accessed using indexes.

```sena
let first = numbers[0]
```

Array elements can be modified when the array binding is mutable.

```sena
var numbers: array<i32, 3> = [1, 2, 3]

numbers[0] = 10
```

The number of elements in an array cannot change after initialization.

## Lists

Lists store multiple elements of the same type and support dynamic resizing.

```sena
let numbers: list<i32> = [1, 2, 3]
```

Unlike arrays, lists can grow or shrink during execution.

```sena
var numbers: list<i32> = [1, 2, 3]

numbers.push(4)
numbers.remove(0)
```

List elements can be accessed using indexes.

```sena
let first = numbers[0]
```

List modifications must follow SENA's ownership and borrowing rules.

## Slices

Slices represent non-owning views into contiguous sequences of elements. They provide access to a portion of an existing collection without copying or allocating new storage for its elements.

```sena
let numbers: array<i32, 5> = [10, 20, 30, 40, 50]

let section: slice<i32> = numbers[1..4]
```

The resulting slice provides access to the elements within the specified range.

SENA distinguishes between immutable and mutable slices.

An immutable slice allows elements to be read but not modified.

```sena
let section: slice<i32> = numbers[1..4]
```

A mutable slice allows modifications to the underlying elements.

```sena
var numbers: array<i32, 5> = [10, 20, 30, 40, 50]

let section: slice_mut<i32> = numbers[1..4]

section[0] = 99
```

Slices do not own the underlying data. Their validity, lifetime, and mutability must follow SENA's ownership and borrowing rules.

## Destructuring

Destructuring allows values to be extracted from compound data structures through pattern-based declarations.

Tuples can be destructured into individual variables.

```sena
let (name, age, active) = ("Samuel", 18, true)
```

Struct fields can also be destructured.

```sena
let { name, age } = user
```

An explicit type annotation can be provided when needed.

```sena
let { name, age }: User = user
```

Fields can be renamed during destructuring.

```sena
let { name: username, age } = user
```

Destructuring can select specific fields without requiring every field to be specified.

The compiler must ensure that destructuring follows the type, ownership, and borrowing rules of the extracted values.

## Collection Initialization

Arrays and lists use square brackets (`[]`) for initialization.

The declared or inferred type determines whether the resulting collection is a fixed-size array or a dynamically sized list.

```sena
let numbers: array<i32, 3> = [1, 2, 3]

let values: list<i32> = [1, 2, 3]
```

The compiler may infer collection types when sufficient type information is available.

```sena
let numbers = [1, 2, 3]
```

In this case, the compiler infers the element type and the fixed array size.

## Collection Iteration

Arrays, lists, slices, and other iterable data structures can be traversed using the `for` loop.

```sena
let numbers: array<i32, 3> = [1, 2, 3]

for number in numbers {
    print(number)
}
```

Iteration must follow the collection's iteration rules and SENA's ownership and borrowing model.

## Data Structure Safety

SENA must ensure that data structures follow its type safety and memory safety guarantees.

The language must prevent invalid field access, incompatible assignments, and unsafe memory operations.

Array and list indexing must follow the language's bounds-checking rules.

Slices must not outlive the data they reference, and mutable access must respect the borrowing rules.

Mutations and references to data structures must respect ownership, borrowing, and concurrency rules.

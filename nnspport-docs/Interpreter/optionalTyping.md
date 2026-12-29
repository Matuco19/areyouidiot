# areyou(an)idiot(?) Interpreter Optional Typing

## Table of Contents

- [areyou(an)idiot(?) Interpreter Optional Typing](#areyouanidiot-interpreter-optional-typing)
  - [Table of Contents](#table-of-contents)
  - [Overview](#overview)
  - [Function Return Types](#function-return-types)
    - [Single Return Type](#single-return-type)
    - [Union Return Types](#union-return-types)
  - [List Typing](#list-typing)
    - [Single Type Lists](#single-type-lists)
    - [Union Type Lists](#union-type-lists)
    - [Nested Lists](#nested-lists)
  - [Dynamic Nature](#dynamic-nature)

## Overview

Neutronscript's optional typing system allows you to add type annotations to your code to improve clarity and catch potential errors. However, it is not a strict, static type system. All type checks are performed at runtime, and type annotations are entirely optional. This means you can mix typed and untyped code freely, providing flexibility during development.

## Function Return Types

You can specify the expected return type of a function using square brackets `[]` after the parameter list.

### Single Return Type

If a function is expected to return a single type, you can specify it like this:

```ayi
function:get_greeting(name: str) [str] [
    return "Hello, " + name
]

get_greeting("World") !# Correct: returns a string
```

If the function returns a value that does not match the annotated type, the interpreter will raise a runtime error.

```ayi
function:get_age(name: str) [int] [
    return "twenty" !# Incorrect: returns a string instead of an integer
]

get_age("John") !# Error: Type mismatch for return value: expected type int, got str
```

### Union Return Types

You can also specify that a function can return one of several possible types (a union type) by listing them, separated by commas.

```ayi
function:parse_value(val) [int, float] [
    if[type(val) == "str"][
        return float(val)
    ]
    return int(val)
]

parse_value("123.45") !# Correct: returns a float
parse_value(123)      !# Correct: returns an int
```

If the function returns a value that is not in the list of specified types, a runtime error will occur.

```ayi
function:process_data(data) [str, bool] [
    return len(data) !# Incorrect: returns an integer
]

process_data([1, 2, 3]) !# Error: Type mismatch for return value: expected type str, or bool, got int
```

## List Typing

You can specify the expected type of elements within a list using the `list[type]` syntax.

### Single Type Lists

This is useful for ensuring that a list only contains elements of a specific type.

```ayi
function:sum_integers(numbers: list[int]) [int] [
    return sum(numbers)
]

sum_integers([1, 2, 3]) !# Correct: all elements are integers
```

If any element in the list does not match the specified type, a runtime error will be raised when the function is called.

```ayi
sum_integers([1, 2.5, 3]) !# Error: Type mismatch for argument 'numbers': expected type list[int], got list
```

### Union Type Lists

You can allow multiple types within a list by separating them with commas.

```ayi
function:sum_numbers(numbers: list[int, float]) [float] [
    return sum(numbers)
]

sum_numbers([1, 2.5, 3]) !# Correct: elements can be int or float
```

### Nested Lists

The list typing syntax also supports nested lists, allowing you to define complex data structures.

```ayi
function:process_matrix(matrix: list[list[int]]) [
    !# ...
]

matrix_a = [[1, 2], [3, 4]]
process_matrix(matrix_a) !# Correct

matrix_b = [[1, 2], [3, "4"]]
process_matrix(matrix_b) !# Error: Type mismatch for argument 'matrix': expected type list[list[int]], got list
```

## Dynamic Nature

It is important to remember that Neutronscript's typing system is dynamic and optional. If you do not provide a type annotation, no type checking will be performed, and the code will be executed as in a traditional dynamically-typed language.

```ayi
function:add(a, b) [
    return a + b
]

add(1, 2)         !# Returns 3
add("a", "b")     !# Returns "ab"
add([1], [2])     !# Returns [1, 2]
```

# Neutronscript Interpreter Function

## Table of Contents

- [Neutronscript Interpreter Function](#neutronscript-interpreter-function)
  - [Table of Contents](#table-of-contents)
  - [Function Overview](#function-overview)
    - [Normal Function](#normal-function)
    - [Anonymous Function](#anonymous-function)
    - [Async Function](#async-function)
  - [Defining a Data Type to an Argument](#defining-a-data-type-to-an-argument)
  - [Defining a default argument](#defining-a-default-argument)
  - [Defining a variable argument](#defining-a-variable-argument)
  - [Calling a function inside a function](#calling-a-function-inside-a-function)
  - [Returning multiple values in function](#returning-multiple-values-in-function)
  - [Closures](#closures)
  - [Partial Application](#partial-application)

## Function Overview

This section provides an overview of the functions type available in the Neutronscript interpreter.

### Normal Function

Normal functions are defined using the `function` keyword.

```nnsp
function:add(a, b)[
    return a + b
]

add(1, 2)
```

### Anonymous Function

Anonymous functions are defined using a variable.

```nnsp
testvar = function(a, b)[
    return a + b
]

testvar(1, 2)
```

The "testvar" variable is now a function that can be called. This is useful for passing functions as arguments to other functions.

### Async Function

Async functions are defined using the `async` keyword.

```nnsp
async:function:add(a, b)[
    return a + b
]

await:add(1, 2)
```

## Defining a Data Type to an Argument

Arguments can be defined in functions using optional types.

```nnsp
function:add(a:int, b:int)[
    return a + b
]

add(1, 2) !# will return 3
```

If the argument is a value that is not a integer, the function will return an error.

```nnsp
add(1, "2") !# will return an error
```

For more advanced typing features, see the [Optional Typing](./optionalTyping.md) documentation.

## Defining a default argument

Default arguments can be defined in functions using the `=` operator.

```nnsp
function:add(a = 1, b = 2)[
    return a + b
]

add() !# will return 3
```

The default argument is optional, so if you don't pass any arguments, the function will use the default value.

## Defining a variable argument

Variable arguments can be defined in functions using the `...` operator.

```nnsp
function:add(...args)[
    return sum(args)
]

add(1, 2, 3, 4, 5) !# will return 15
```

The "args" defined in the function is a list data type. In this case the args value is `[1, 2, 3, 4, 5]`, so you can call args[0] to get the first argument, args[1] to get the second argument, and so on.

## Calling a function inside a function

Functions can be called inside other functions.

```nnsp
function:add(a, b)[
    return a + b
]

function:add2(a, b)[
    return add(a, b)
]
```

Other example is the fibonacci sequence.

```nnsp
function:fibonacci(n)[
    if[n <= 1][
        return n
    ]
    return fibonacci(n - 1) + fibonacci(n - 2)
]

fibonacci(10) !# will return 55
```

## Returning multiple values in function

Functions can return multiple values using the `return` keyword.

```nnsp
function:add(a, b)[
    sum = a + b
    diff = a - b
    return sum, diff
]

result = add(10, 5)

result[0] !# will return 15
result[1] !# will return 5
```

## Closures

Closures are functions that capture the environment in which they were created. This allows them to access variables from their surrounding scope even after that scope has finished executing.

```nnsp
function:createMultiplicator(n)[
    function:multiplicator(x)[
        return x * n !# 'n' is the closure variable
    ]
    return multiplicator
]
mult3 = createMultiplicator(3)
print("Closure (3 * 9): ${mult3(9)}")
```

In this example, `createMultiplicator` returns a function that multiplies its argument by `n`, which is defined in the outer function's scope. The returned function retains access to `n` even after `createMultiplicator` has finished executing. This allows for powerful abstractions and encapsulation of behavior in Neutronscript.

## Partial Application

Partial application is a feature that allows you to create new functions by pre-filling some of the arguments of an existing function. This is done by using an underscore (`_`) as a placeholder for arguments that will be provided later.

```nnsp
function:add(a, b)[
    return a + b
]

!# Create a new function that always adds 5
add5 = add(5, _)

print(add5(10)) !# returns 15
```

This creates a new function `add5` that takes one argument. For a more detailed explanation and advanced use cases, see the [Partial Application](./partialApplication.md) documentation.

# Partial Application in NeutronScript

## Table of Contents

- [Partial Application in NeutronScript](#partial-application-in-neutronscript)
  - [Table of Contents](#table-of-contents)
  - [Overview](#overview)
  - [Syntax](#syntax)
  - [Basic Example](#basic-example)
  - [How It Works](#how-it-works)
  - [Chaining Partial Applications](#chaining-partial-applications)
  - [Use Cases](#use-cases)
    - [Creating Specialized Functions](#creating-specialized-functions)
    - [Event Listeners and Callbacks](#event-listeners-and-callbacks)

## Overview

Partial application is a powerful feature in NeutronScript that allows you to create new functions by pre-filling some of the arguments of an existing function. This is particularly useful for creating specialized versions of more general functions, which can lead to cleaner and more readable code.

## Syntax

To create a partially applied function, you call a function as you normally would, but you use an underscore (`_`) as a placeholder for any arguments you want to leave unspecified.

```nnsp
new_function = original_function(arg1, _, arg3, ...)
```

The result is a new function that, when called, will fill in the placeholders with the arguments it receives.

## Basic Example

Consider a simple `add` function that takes two arguments:

```nnsp
function:add(a, b)[
    return a + b
]
```

You can create a new function that always adds `5` to its argument by partially applying `add`:

```nnsp
add5 = add(5, _)
```

Now, `add5` is a new function that takes a single argument and adds `5` to it.

```nnsp
result = add5(10) !# result is 15
print("5 + 10 =", result)
```

You can also use placeholders for any argument position:

```nnsp
add_to_20 = add(_, 20)
result = add_to_20(7) !# result is 27
print("7 + 20 =", result)
```

## How It Works

When you call a function with one or more `_` placeholders, NeutronScript does not execute the function immediately. Instead, it creates a new function, often called a "partial function," that "remembers" the original function and the arguments you've already provided.

When you later call this new partial function, the arguments you provide are used to fill in the placeholders from left to right. If all placeholders are filled, the original function is executed with the complete set of arguments.

## Chaining Partial Applications

You can also create new partial functions from existing ones. This allows you to build up complex functions in a series of simple steps.

```nnsp
function:process(a, b, c, d)[
    return a + b * c - d
]

!# Create a partial function with the first argument filled
process_with_10 = process(10, _, _, _)

!# Create another partial function from the previous one
process_with_10_and_5 = process_with_10(5, _, _)

!# Now, call the final function with the remaining arguments
result = process_with_10_and_5(3, 2) !# 10 + 5 * 3 - 2 = 23
print("10 + 5 * 3 - 2 =", result)
```

## Use Cases

Partial application is a versatile feature with many practical applications.

### Creating Specialized Functions

You can create more specialized, readable functions from general-purpose ones. For example, if you have a generic `log` function, you can create specialized versions for different log levels:

```nnsp
function:log(level, message)[
    print("[${level}] ${message}")
]

info = log("INFO", _)
warn = log("WARN", _)
error = log("ERROR", _)

info("This is an informational message.")
warn("This is a warning message.")
error("This is an error message.")
```

### Event Listeners and Callbacks

Partial application is also very useful when working with functions that take other functions as arguments, such as event listeners or callbacks.

```nnsp
function:handle_click(element, event)[
    print("Clicked on ${element} with event: ${event}")
]

!# In a real application, 'on_click' would be provided by a UI framework
!# on_click(callback)

!# Create a specialized handler for a specific button
button_handler = handle_click("LoginButton", _)

!# Register the handler
!# on_click(button_handler)
```

This makes the code cleaner and more modular, as you can easily create and reuse specialized handlers for different events and elements.

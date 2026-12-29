# Neutronscript Statements: if/else/elif

## Table of Contents

- [Neutronscript Statements: if/else/elif](#neutronscript-statements-ifelseelif)
  - [Table of Contents](#table-of-contents)
  - [Conditional Statements Overview](#conditional-statements-overview)
  - [if Statement](#if-statement)
  - [else Statement](#else-statement)
  - [elif Statement](#elif-statement)
  - [Ternary Operator](#ternary-operator)
    - [Syntax](#syntax)
    - [Example](#example)

## Conditional Statements Overview

Conditional statements allow you to execute different blocks of code depending on whether a certain condition is true or false. See [logicOperators](./logicOperators.md) to learn all about supported operators for conditional and other statements.

## if Statement

The `if` statement is the most basic conditional statement. It executes a block of code only if the specified condition is true.

```nnsp
x = 10
if[x > 5][
    print("x is greater than 5")
]
```

## else Statement

The `else` statement can be used in conjunction with an `if` statement to execute a block of code when the `if` condition is false.

```nnsp
x = 3
if[x > 5][
    print("x is greater than 5")
], else[
    print("x is not greater than 5")
]
```

## elif Statement

The `elif` statement allows you to check multiple conditions. It is short for "else if".

```nnsp
x = 5
if[x > 5][
    print("x is greater than 5")
], elif[x == 5][
    print("x is equal to 5")
], else[
    print("x is less than 5")
]
```

## Ternary Operator

The ternary operator is a concise way to write a conditional expression. It is a shorthand for an `if/else` statement that returns a value.

### Syntax

```nnsp
if[<condition>][<true_expression>], else[<false_expression>]
```

### Example

```nnsp
x = 10
result = if[x > 5]["x is greater than 5"], else["x is not greater than 5"]
print(result) !# will print "x is greater than 5"
```

The ternary operator can be used anywhere an expression is expected, such as in an assignment, as a function argument, or within a list comprehension.

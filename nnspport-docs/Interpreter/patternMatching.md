# areyou(an)idiot(?) Interpreter Pattern Matching

## Table of Contents

- [areyou(an)idiot(?) Interpreter Pattern Matching](#areyouanidiot-interpreter-pattern-matching)
  - [Table of Contents](#table-of-contents)
  - [Pattern Matching Overview](#pattern-matching-overview)
  - [match](#match)
  - [Match with if/while](#match-with-ifwhile)
  - [Match with values](#match-with-values)
  - [Match with While](#match-with-while)

## Pattern Matching Overview

Pattern Matching is a statement that allows you to match a type or value against a pattern.

## match

```ayi
function:some_function()[
    return 19
]

value = some_function()

match(value)[
    int = print("Integer value: " + value),
    float = print("Float value: " + value),
    str = print("String value: " + value),
    _   = print("Other type")
]
```

This will return "Integer value: 19".
The match statement will check the type of the value and execute the corresponding block. The `_` is a wildcard that will match any value that is not matched by the other defined patterns.

## Match with if/while

Match can also be used inside an if or while statement to check the type of a value and execute the corresponding block.

```ayi
x = 12

if[match(x)[int]][
    print("Is an integer: " + x)
], else[
    print("Is not an integer")
]


while[match(x)[int]][
    print("Still an integer: " + x)
    x = "no longer an integer"
]
```

This will return "Is an integer: 12" and start the loop of "Still an integer: 12" but stop when set x as "Is not an integer".

## Match with values

Match can also be used to match a value against a specific value.

```ayi
x = 12

match(x)[
    12 = print("x is 12")
    _   = print("x is not 12")
]
```

This will return "x is 12".

## Match with While

Match can also be used inside a while statement to check the type of a value and execute the corresponding block.

```ayi
x = 12

while[match(x)[int]][
    print("Still an integer: " + x)
    x = "no longer an integer"
]
```

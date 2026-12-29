# areyou(an)idiot(?) Interpreter Syntax

## Table of Contents

- [areyou(an)idiot(?) Interpreter Syntax](#areyouanidiot-interpreter-syntax)
  - [Table of Contents](#table-of-contents)
  - [Syntax Overview](#syntax-overview)
  - [Comments](#comments)
  - [Variables](#variables)
  - [Functions](#functions)
  - [Classes](#classes)
  - [Imports](#imports)
  - [Decorators](#decorators)
  - [Match](#match)
  - [Ternary Operator](#ternary-operator)
  - [List Comprehensions](#list-comprehensions)

## Syntax Overview

areyou(an)idiot(?) Interpreter is a programming language that uses a syntax similar to Python or JavaScript.

## Comments

Comments are used to explain the code. They are not executed by the interpreter.

```ayi
!# This is a comment
```

Neutronscript Interpreter supports multi-line comments.

```ayi
<# This is a
multi-line comment
#>
```

## Variables

Variables are used to store data. They are dynamic typed, so you don't need to specify the type of the variable. See [Variable Documentation](./variable.md) to learn more.

```ayi
var1 = 10
```

## Functions

Functions are used to store code that can be reused. See [Function Documentation](./function.md) to learn more.

```ayi
function:my_function()[
    return 10
]
```

## Classes

Classes are used to create objects. See [Class Documentation](./class.md) to learn more.

```ayi
class:MyClass[
    var1 = 10
]
```

## Imports

Imports are used to import modules. See [Imports Documentation](./imports.md) to learn more.

```ayi
import:module_name
```

To import local files, use:

```ayi
import:local.fileorfolder
```

## Decorators

Decorators are used to modify the behavior of functions or classes. See [Decorator Documentation](./decorator.md) to learn more.

```ayi
function:decorator_name(f)[
    print("Decorating function")
    return f
]

@decorator_name
function:my_function()[
    return 10
]
```

## Match

Match is used to match a value against a pattern. See [Pattern Matching Documentation](./patternMatching.md) to learn more.

```ayi
match(value)[
    int = print("Integer value: " + value),
    float = print("Float value: " + value),
    str = print("String value: " + value),
    _   = print("Other type")
]

x = 12

if[match(x)[int]][
    print("Is an integer: " + x)
], else[
    print("Is not an integer")
]

```

## Ternary Operator

The ternary operator provides a concise way to write conditional expressions. See [Conditional Statements Documentation](./Statements/ifElseElif.md) for more details.

```ayi
result = if[x > 0]["Positive"], else["Non-positive"]
```

## List Comprehensions

List comprehensions offer a compact syntax for creating lists from iterables. See the [Loops Documentation](./Statements/loop.md) to learn more.

```ayi
squares = [for[x in range(1, 6)][x * x]]
```

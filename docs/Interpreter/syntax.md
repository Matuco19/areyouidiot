# areyou(an)idiot(?) Language Syntax

AYI (areyouidiot) uses Python-like/Javascript-like expressions and keywords, with square brackets for blocks and conditions. See [Variables & Assignment](variable.md) for assignment rules, and the [language overview](../README.md) for the full reference.

## Table of Contents

- [areyou(an)idiot(?) Language Syntax](#areyouanidiot-language-syntax)
  - [Table of Contents](#table-of-contents)
  - [Syntax overview](#syntax-overview)
  - [Comments](#comments)
  - [Identifiers and statements](#identifiers-and-statements)
  - [Variables](#variables)
  - [Functions](#functions)
  - [Classes](#classes)
  - [Imports](#imports)
  - [Pattern matching](#pattern-matching)
  - [List comprehensions](#list-comprehensions)
  - [Conditional expressions](#conditional-expressions)

## Syntax overview

AYI programs are made of statements separated by newlines. Blocks use `[` and `]`; parentheses group expressions and hold call arguments. Arrays also use square brackets, and dictionaries use braces.

```ayi
fn:greet(name:str) [str] [
    if[name == ""] [
        return "Hello!"
    ]
    return "Hello, ${name}!"
]

print(greet("Ada"))
```

The opening bracket after a function, class, or control-flow header starts a block. An opening bracket that touches an expression can instead index it, as in `items[0]`. Empty blocks (`[]`) are valid. Newlines can appear inside grouped expressions and after operators, commas, or `=`.

## Comments

Use `!#` for a comment that ends at the newline:

```ayi
answer = 42 !# Explain the value
!# This whole line is a comment
```

Use `<#` and `#>` to delimit a multiline comment:

```ayi
<# This comment can span
   more than 
   one line. 
   #>
answer = 42
```

Multiline comments can also appear between tokens on one line. They must have a closing `#>`.

## Identifiers and statements

Identifiers use ASCII letters, digits, and underscores, and cannot start with a digit. AYI keywords cannot be used as identifiers. Unicode identifiers and semicolon statement separators are not supported.

The language keywords include `import`, `as`, `if`, `elif`, `else`, `unless`, `for`, `in`, `while`, `try`, `catch`, `finally`, `fn`, `class`, `return`, `break`, `continue`, `true`, `false`, `null`, `and`, `or`, `not`, and `match`.

## Variables

Assignment creates or updates a variable. A type annotation is optional:

```ayi
count = 10
count += 1
label:str = "items"
```

For multiple targets, use commas:

```ayi
left, right = 1, 2
```

See [Variables & Assignment](variable.md) for annotations, compound operators, unpacking, and assignable collection targets.

## Functions

Declare a named function with `fn:name(...)` followed by a bracketed body. Parameter annotations, defaults, variadic parameters, and return annotations are optional:

```ayi
fn:add(a:i64, b:i64 = 0) [i64] [
    return a + b
]

print(add(5, 3)) !# 8
```

The return annotation follows the parameter list in its own brackets. Multiple accepted return types can be listed, such as `[i32, i64]`. AYI also supports anonymous functions using `fn(...) [...]`:

```ayi

anom = fn()[
    print("wow anonymous")
]

anom()
```

## Classes

Declare a class with `class:Name` and a bracketed body. Parentheses after the name are optional when there is no parent. Class bodies contain field assignments and methods declared with `fn:`. Use `__init__` for the constructor method:

```ayi
class:Point [
    x = 0
    y = 0

    fn:__init__(self, x, y) [
        self.x = x
        self.y = y
    ]
]

point = Point(3, 4)
```

Single inheritance uses a parent name in parentheses: `class:ColoredPoint(Point) [...]`. Methods receive the instance as their first parameter, conventionally named `self`.

## Imports

Use `import:` followed by a module name. Add `as` to choose a binding name:

```ayi
import:math
import:json as js
```

Local modules use a `local.` path, with dots between path components:

```ayi
import:local.helpers
import:local.tools.formatting as fmt
```

The exact file resolution rules and supported built-in modules are in [Language Imports](imports.md).

## Pattern matching

`match(value)[pattern]` tests whether a value matches a type or literal pattern and returns a boolean:

```ayi
value = 12
if[match(value)[int]][
    print("value is an integer")
]
```

To select a result, add `= expression` after each pattern. AYI checks arms in order and evaluates the body of the first matching arm. `_` matches any value and is commonly used as a fallback:

```ayi
value = "hello"

description = match(value)[
    int = "integer: ${value}",
    str = "string: ${value}",
    _ = "another type"
]
print(description)
```

Patterns can be supported type names, literal values, `_`, or alternatives separated by `||` or `or`. For example, `int || str` matches either type, and `1 || 2` matches either number. Arm bodies can also be blocks:

```ayi
value = "hello"

description = match(value)[
    int = "integer: ${value}",
    str = [
        print("hey")
        "string ${value}"
    ],
    _ = "another type"
]
print(description)
```

See [Language Pattern Matching](patternMatching.md) for the supported patterns and behavior.

## List comprehensions

Use `[for[targets in iterable][body]]` to create an array from an iterable. The body maps each item to a value. A body written as `if[condition][expression]` without `else` filters items:

```ayi
doubled = [for[x in range(1, 5)][x * 2]]
evens = [for[x in range(10)][if[x % 2 == 0][x]]]
labels = [for[x in range(1, 4)][if[x == 2]["two"], else["other"]]]
```

Comprehension targets support the same comma-separated unpacking and optional type annotations as `for` loop targets. Comprehension variables are local to the comprehension and do not overwrite names in the surrounding scope. See [List Comprehensions](comprehensions.md) for more details.

## Conditional expressions

`if[condition][then-value]` evaluates to the `then` value when the condition is truthy and to `null` otherwise. Add `else[value]` to provide a value for the false case. The comma before `else` is optional:

```ayi
sign = if[number >= 0]["positive"], else["negative"]
message = if[ready]["go"]
```

Only the selected value expression is evaluated. Conditional expressions can be nested and used anywhere an expression is accepted. They are distinct from `if` statements, whose bracketed body contains statements.

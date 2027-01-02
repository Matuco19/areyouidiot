# areyou(an)idiot(?) Pattern Matching

AYI `match` expression can test whether a value matches a pattern or select a result from ordered pattern arms. A pattern can check a runtime type, compare against a literal value, match any value with `_`, or combine alternatives.

## Table of Contents

- [areyou(an)idiot(?) Pattern Matching](#areyouanidiot-pattern-matching)
  - [Table of Contents](#table-of-contents)
  - [Boolean pattern tests](#boolean-pattern-tests)
  - [Ordered match arms](#ordered-match-arms)
  - [Patterns](#patterns)
    - [Type patterns](#type-patterns)
    - [Literal patterns](#literal-patterns)
    - [Wildcard pattern](#wildcard-pattern)
    - [Alternative patterns](#alternative-patterns)
  - [Match arm bodies](#match-arm-bodies)
  - [Use `match` in conditions](#use-match-in-conditions)

## Boolean pattern tests

The form `match(value)[pattern]` evaluates to `true` when the value matches the pattern and `false` otherwise. It is an expression, so it can be used in conditions or assigned to a variable:

```ayi
value = 19
is_integer = match(value)[int]
print(is_integer) !# true

if[match(value)[int]][
    print("value is an integer")
], else[
    print("value is not an integer")
]
```

## Ordered match arms

Use `match(value)[pattern = expression, ...]` to evaluate arms in order. The first matching arm supplies the result. If no arm matches, the expression evaluates to `null`:

```ayi
value = 19
description = match(value)[
    int = "integer: ${value}",
    str = "string: ${value}",
    _ = "another type"
]
print(description) !# integer: 19
```

Separate arms with commas. A comma is required between adjacent arms, including when the arms appear on separate lines. Put a wildcard arm last when it should act as a fallback; because AYI uses the first matching arm, later arms after `_` cannot be reached.

The subject expression is evaluated once. Pattern checks proceed in source order until one matches.

## Patterns

### Type patterns

A supported type name matches values of that runtime type. For example:

```ayi
match(value)[
    int = "integer",
    float = "float",
    str = "string",
    _ = "other"
]
```

Supported names include `int`/`i64`, `i8`, `i16`, `i32`, `i128`, `u8`, `u16`, `u32`, `u64`, `u128`, `float`/`f64`, `f32`, `f16`, `f8`, `str`/`string`, `bool`, `bigint`, `array`/`list`, `dict`, `fn`, `any`, and class names. A class type pattern also matches instances of its subclasses.

### Literal patterns

Literal patterns match a specific integer, float, bigint, string, boolean, or `null` value. Negative numeric literals are supported:

```ayi
status = match(code)[
    200 = "ok",
    404 = "not found",
    -1 = "unavailable",
    _ = "other status"
]
```

Numeric literal patterns use AYI's numeric equality rules, so `1` also matches `1.0`. String patterns must be plain string literals; string interpolation is not allowed in a pattern.

### Wildcard pattern

`_` matches any value:

```ayi
label = match(value)[
    null = "missing",
    _ = "provided"
]
```

### Alternative patterns

Separate pattern alternatives with `||` or the keyword `or`. An alternative matches when any one of its patterns matches:

```ayi
quarter = match(month)[
    1 || 2 || 3 = "Q1",
    4 || 5 || 6 = "Q2",
    7 || 8 || 9 = "Q3",
    10 || 11 || 12 = "Q4",
    _ = "unknown"
]

kind = match(value)[
    int || float = "number",
    str or bool = "text or boolean",
    _ = "other"
]
```

Alternatives can combine type names, literal values, and `_`. They work in both boolean pattern tests and ordered match arms. Arms are still checked in order, and an alternative arm matches as soon as one of its patterns matches.

## Match arm bodies

An arm body can be an expression or a block of statements. An expression body evaluates to its value. A block runs in the current scope and evaluates to its last expression statement; if it has no expression result, its value is `null`.

```ayi
message = match(value)[
    int = [
        label = "number"
        print("matched ${value}")
        label
    ],
    _ = "not a number"
]
```

A one-line array expression is still an expression body:

```ayi
pair = match(value)[
    int = [value, value],
    _ = []
]
```

## Use `match` in conditions

Because a boolean pattern test is an expression, it can control `if` and `while` statements:

```ayi
x = 12

if[match(x)[int]][
    print("integer: ${x}")
], else[
    print("not an integer")
]

while[match(x)[int]][
    print("still an integer: ${x}")
    x = "finished"
]
```

The loop runs once. After `x` becomes a string, `match(x)[int]` evaluates to `false` and the loop ends.

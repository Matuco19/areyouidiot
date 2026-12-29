# areyou(an)idiot(?) Language Variables & Assignment

Variables hold values that a program can read and update. AYI does not require a declaration keyword. Assign to a name with `=` to create or update a variable.

## Table of Contents

- [areyou(an)idiot(?) Language Variables \& Assignment](#areyouanidiot-language-variables--assignment)
  - [Table of Contents](#table-of-contents)
  - [Variable Overview](#variable-overview)
  - [Defining and Updating Variables](#defining-and-updating-variables)
  - [Type Annotations](#type-annotations)
  - [Making a Expression](#making-a-expression)
  - [Multiple-target Assignment](#multiple-target-assignment)
  - [Assignment Operators](#assignment-operators)
    - [Assignment to Collections and Attributes](#assignment-to-collections-and-attributes)
  - [Expression operators](#expression-operators)
  - [Logical Defaults With `or`](#logical-defaults-with-or)
  - [Complex Assignments](#complex-assignments)
    - [Chained Assignments](#chained-assignments)
    - [Multiple Assignments with Complex Targets](#multiple-assignments-with-complex-targets)

## Variable Overview

Variables are used to store data in the interpreter. In AYI, the variables are dynamicly typed, but you can optionally define a data type to a variable. To see all supported data types, see [Data Types Documentation](./DataTypes/index.md).

## Defining and Updating Variables

Use `=` to create a variable or replace the value of an existing variable:

```ayi
count = 19
count = count + 1
print(count) !# 20
```

Names start with a letter or underscore. The remaining characters can include letters, digits, and underscores. A name cannot start with a digit, and language keywords cannot be used as variable names.

Look that you don't need to define a variable keyword, like `let`, `const`, etc.

AYI variables are dynamically typed by default. A variable can hold values of different types over time:

```ayi
value = 10
value = "ten"
```

Assignment updates the nearest existing user binding in the current scope chain. If no such binding exists, AYI creates the name in the current scope.

## Type Annotations

Add `:type` after a variable name to check the value against a type:

```ayi
count:i64 = 10
count = 11       !# valid: count remains an i64 binding
count = "eleven" !# runtime type error
```

An annotation is checked when the value is assigned. The binding stays type-checked on later assignments. Annotating an existing name again replaces its annotation:

```ayi
value:i64 = 10
value:str = "ten" !# value now has a str annotation
```

AYI also applies annotations to function parameters and return values. Integer annotations enforce their ranges; for example, assigning `128` to an `i8` variable raises an error. Float annotations such as `f32`, `f16`, and `f8` round values to their supported precision on assignment.

Use a type name supported by AYI, such as `i64`, `i32`, `u8`, `f64`, `str`, `bool`, `array`, `dict`, `bigint`, or `any`. The [/DataTypes/](DataTypes/) lists the supported type names and their behavior.

Typed declarations use plain `=`. Compound assignment with an annotation, such as `count:i64 += 1`, is a syntax error. Declare first and then update:

```ayi
count:i64 = 0
count += 1
```

## Making a Expression

You can make a expression to a variable using the `=` operator.

```ayi
var1 = 1 + 2 + (3 * 4)
```

AYI applies its operator precedence rules, so multiplication binds more tightly than addition and parentheses make grouping explicit.

## Multiple-target Assignment

Separate targets and values with commas to assign several names in one statement:

```ayi
first, second = 1, 2
first, second = second, first !# swap the values
```

The right-hand side may instead be one array. Its length must match the number of targets:

```ayi
red, green, blue = [255, 128, 0]
```

With one target and a comma-separated right-hand side, AYI creates an array:

```ayi
coordinates = 4, 9
print(coordinates) !# [4, 9]
```

Nested destructuring patterns are not supported. Compound assignment requires exactly one target and one right-hand value.

## Assignment Operators

Assignment operators update a variable or an assignable collection target. Compound assignment reads the current value, applies the corresponding arithmetic operation, and writes the result back. The target must already have a value for compound assignment.

| Operator | Meaning | Example |
|---|---|---|
| `=` | Assign a value | `x = 5` |
| `+=` | Add, then assign | `x += 2` |
| `-=` | Subtract, then assign | `x -= 2` |
| `*=` | Multiply, then assign | `x *= 2` |
| `/=` | Divide, then assign | `x /= 2` |
| `//=` | Floor-divide, then assign | `x //= 2` |
| `%=` | Take the remainder, then assign | `x %= 2` |
| `**=` | Raise to a power, then assign | `x **= 2` |

For example:

```ayi
x = 15
x //= 2
x += 3
print(x) !# 10
```

`/=` uses division and can produce a float. `//=` uses floor division. Compound assignment does not create an undefined name:

```ayi
missing += 1 !# error: undefined variable 'missing'
```

### Assignment to Collections and Attributes

Assignment targets can be variable names, indexed values, and dictionary attributes. Targets can be chained:

```ayi
matrix = [[1, 2], [3, 4]]
matrix[0][1] = 20

users = [{"name": "Jong"}, {"name": "Bob"}]
users[0]["name"] = "Matuco19"
users[1]["status"] = "active"
```

Multiple targets can include indexes or attributes:

```ayi
values = [0, 0, 0]
values[0], values[2] = 10, 30
```

Strings are immutable and cannot be assignment targets. Slice assignment is not supported. Index or attribute assignment fails at runtime if the target value does not support that operation.

## Expression operators

The arithmetic operators can be used inside expressions and in compound assignments.

| Operator | Operation | Example result |
|---|---|---|
| `+` | Addition | `1 + 2` is `3` |
| `-` | Subtraction | `1 - 2` is `-1` |
| `*` | Multiplication | `3 * 4` is `12` |
| `/` | Division | `1 / 2` is `0.5` |
| `//` | Floor Division | `1 // 2` is `0` |
| `%` | Remainder | `10 % 3` is `1` |
| `**` | Exponentiation | `2 ** 3` is `8` |

The division operators can raise an error when the divisor is zero. Integer `+`, `-`, `*`, and `**` promote to `bigint` if the result exceeds the ordinary integer range.

## Logical Defaults With `or`

The `or` and `||` operators short-circuit and return one of their operands. They are often used to provide a fallback when the first value is falsy:

```ayi
configuredLimit = 0
limit = configuredLimit || 100
print(limit) !# 100
```

AYI considers `false`, `0`, `0.0`, `0n`, `""`, `[]`, `{}`, and `null` falsy. Other values are truthy. The right operand is evaluated only if the left operand is falsy. If all operands in a chain are falsy, the final operand is returned:

```ayi
choice = null || false || "default"
print(choice) !# default
```

`or` and `||` have the same behavior. `and` and `&&` are the corresponding short-circuit conjunction operators.

## Complex Assignments

Beyond simple assignments, AYI supports more advanced patterns for assigning values, which can make your code more concise and readable.

### Chained Assignments

Chained assignments allow you to directly modify nested data structures, such as lists within lists or dictionaries within lists.

**Example with nested lists:**

```ayi
!# Define a 2x2 matrix
matrix = [[1, 2], [3, 4]]

!# Modify the element in the first row, second column
matrix[0][1] = 20

print(matrix) !# will return [[1, 20], [3, 4]]
```

**Example with dictionaries in a list:**

```ayi
!# A list of dictionaries
users = [{"name": "Alice", "id": 1}, {"name": "Bob", "id": 2}]

!# Change the name of the first user
users[0]["name"] = "Alicia"

!# Add a new field to the second user's dictionary
users[1]["status"] = "active"

print(users) !# will return [{"name": "Alicia", "id": 1}, {"name": "Bob", "id": 2, "status": "active"}]
```

### Multiple Assignments with Complex Targets

You can also combine multiple assignments with indexed targets, allowing you to modify multiple parts of a data structure in a single line.

```ayi
!# A simple list
data = [0, 0, 0, 0]

!# Assign to multiple indices at once
data[0], data[3] = 10, 40

print(data) !# will return [10, 0, 0, 40]

!# This also works with more complex, chained targets
matrix = [[0, 0], [0, 0]]
matrix[0][0], matrix[1][1] = 1, 4

print(matrix) !# will return [[1, 0], [0, 4]]
```

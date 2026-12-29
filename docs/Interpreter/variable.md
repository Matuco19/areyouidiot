# areyou(an)idiot(?) Interpreter Variable

## Table of Contents

- [areyou(an)idiot(?) Interpreter Variable](#areyouanidiot-interpreter-variable)
  - [Table of Contents](#table-of-contents)
  - [Variable Overview](#variable-overview)
  - [Defining a variable](#defining-a-variable)
  - [Defining a data type to a variable](#defining-a-data-type-to-a-variable)
  - [Making a Expression](#making-a-expression)
  - [Making multiple variables in one line](#making-multiple-variables-in-one-line)
  - [Assignment Operators](#assignment-operators)
    - [Compound Assignment](#compound-assignment)
    - [Addition Assignment](#addition-assignment)
    - [Subtraction Assignment](#subtraction-assignment)
    - [Multiplication Assignment](#multiplication-assignment)
    - [Exponentiation Assignment](#exponentiation-assignment)
    - [Division Assignment](#division-assignment)
    - [Floor division Assignment](#floor-division-assignment)
    - [Modulo Assignment](#modulo-assignment)
  - [Expression Operators](#expression-operators)
    - [Addition](#addition)
    - [Subtraction](#subtraction)
    - [Multiplication](#multiplication)
    - [Division](#division)
    - [Modulo](#modulo)
    - [Increment \[NON-EXISTENT\]](#increment-non-existent)
    - [Decrement \[NON-EXISTENT\]](#decrement-non-existent)
    - [Exponentiation](#exponentiation)
    - [Floor Division](#floor-division)
  - [Default Value](#default-value)
  - [Complex Assignments](#complex-assignments)
    - [Chained Assignments](#chained-assignments)
    - [Multiple Assignments with Complex Targets](#multiple-assignments-with-complex-targets)

## Variable Overview

Variables are used to store data in the interpreter. In AYI, the variables are dynamicly typed, but you can optionally define a data type to a variable. To see all supported data types, see [Data Types Documentation](./DataTypes/index.md).

## Defining a variable

Variables are defined using the `=` operator.

```ayi
var1 = 19
```

Look that you don't need to define a variable keyword, like `let`, `const`, etc.
Note that you can't define a variable with a name starting with a number, or with a special character. The variable name must start with a letter or an underscore.

## Defining a data type to a variable

You can define a data type to a variable using the `:` operator.

```ayi
var1:int = 1
```

The variable "var1" is now a integer (i64) variable. If you try to assign a value that is not a integer, the interpreter will return an error.

```ayi
var1:int = "1" !# will return an error
```

Typed declarations cannot use compound assignment:

```ayi
x:i64 += 1     !# syntax error
```

See [/DataTypes/](DataTypes/) for all type names.

## Making a Expression

You can make a expression to a variable using the `=` operator.

```ayi
var1 = 1 + 2 + (3 * 4)
```

The variable "var1" is now a integer variable. The expression is evaluated from left to right.

## Making multiple variables in one line

You can make multiple variables in one line using the `,` operator.

```ayi
var1, var2 = 1, 2

print(var1) !# will return 1
print(var2) !# will return 2
```

## Assignment Operators

Assignment operators are used to assign a value to a variable. The most common assignment operator is `=`, but there are other assignment operators that can be used to perform operations on the variable and assign the result back to the variable.

### Compound Assignment

The assignment operator `=` is used to assign a value to a variable.

```ayi
var1 = 1
```

This will assign the value `1` to the variable "var1". If the variable "var1" already exists, its value will be updated to `1`. If it does not exist, it will be created with the value `1`.

### Addition Assignment

The addition assignment operator `+=` is used to add a value to a variable and assign the result back to the variable.

```ayi
var1 = 1
var1 += 2
```

This will add `2` to the value of "var1", resulting in `3`. If "var1" does not exist, it will raise an error.

### Subtraction Assignment

The subtraction assignment operator `-=` is used to subtract a value from a variable and assign the result back to the variable.

```ayi
var1 = 1
var1 -= 2
```

This will subtract `2` from the value of "var1", resulting in `-1`. If "var1" does not exist, it will raise an error.

### Multiplication Assignment

The multiplication assignment operator `*=` is used to multiply a variable by a value and assign the result back to the variable.

```ayi
var1 = 10
var1 *= 2
```

This will multiply the value of "var1" by `2`, resulting in `20`. If "var1" does not exist, it will raise an error.

### Exponentiation Assignment

The exponentiation assignment operator `**=` is used to raise a variable to a specified power and assign the result back to the variable.

```ayi
var1 = 10
var1 **= 3
```

This will raise the value of "var1" to the power of `3`, resulting in `1000`. If "var1" does not exist, it will raise an error.

### Division Assignment

The division assignment operator `/=` is used to divide a variable by a value and assign the result back to the variable.

```ayi
var1 = 10
var1 /= 2
```

This will divide the value of "var1" by `2`, resulting in `5.0`. If "var1" does not exist, it will raise an error.

### Floor division Assignment

The floor division assignment operator `//=` is used to perform floor division of a value using the variable value and assign the result back to the variable.

```ayi
var1 = 15
var1 //= 2
```

This will divide "var1" by `2` and round the result down to the nearest number, resulting in `7`. If "var1" does not exist, it will raise an error.

### Modulo Assignment

The modulo assignment operator `%=` is used to calculate the remainder of dividing a variable by a value and assign the result back to the variable.

```ayi
var1 = 15
var1 %= 2
```

This calculate the remainder when dividing "var1" by `2`, resulting in `1`. If "var1" does not exist, it will raise an error.

## Expression Operators

Expression operators are used to make a expression to a variable.

### Addition

Addition is a operator that adds two values.

```ayi
var1 = 1 + 2
```

This will return the integer `3`.

### Subtraction

Subtraction is a operator that subtracts two values.

```ayi
var1 = 1 - 2
```

This will return the integer `-1`.

### Multiplication

Multiplication is a operator that multiplies two values.

```ayi
var1 = 1 * 2
```

This will return the integer `2`.

### Division

Division is a operator that divides two values.

```ayi
var1 = 1 / 2
```

This will return the float `0.5`.

### Modulo

Modulo is a operator that returns the remainder of a division.

```ayi
var1 = 10 % 3
```

This will return the integer `1`.

### Increment [NON-EXISTENT]

The increment operator increments (adds one to) its operand and returns the value before or after the increment, depending on where the operator is placed.
If used postfix, with operator after operand (for example, `x++`), the increment operator increments and returns the value before incrementing.
If used prefix, with operator before operand (for example, `++x`), the increment operator increments and returns the value after incrementing.

```ayi
var1 = 1
var2 = var1++
```

This will return the integer `2` for "var1" and `1` for "var2".

```ayi
var1 = 1
var2 = ++var1
```

This will return the integer `2` for "var1" and `2` for "var2".

### Decrement [NON-EXISTENT]

The decrement operator decrements (subtracts one from) its operand and returns the value before or after the decrement, depending on where the operator is placed.
If used postfix, with operator after operand (for example, `x--`), the decrement operator decrements and returns the value before decrementing.
If used prefix, with operator before operand (for example, `--x`), the decrement operator decrements and returns the value after decrementing.

```ayi
var1 = 1
var2 = var1--
```

This will return the integer `0` for "var1" and `1` for "var2".

```ayi
var1 = 1
var2 = --var1
```

This will return the integer `0` for "var1" and `0` for "var2".

### Exponentiation

Exponentiation is a operator that raises a value to the power of another value.

```ayi
var1 = 2 ** 3
```

This will return the integer `8`.

### Floor Division

Floor division is a operator that divides two values and returns the floor of the result.

```ayi
var1 = 1 // 2
```

This will return the integer `0`.

## Default Value

A default value is a fallback used when an expression evaluates to a falsy value.

```ayi
var1 = 10 || 1
```

The `||` operator uses short-circuit evaluation, meaning that subsequent operands are evaluated only when necessary.

The right-hand operand is evaluated only if the left-hand operand is falsy. Otherwise, the left-hand operand is returned. This expression evaluates to `10` because it is not a falsy value.

```ayi
var1 = null || 1
```

This expression evaluates to `1` because null is considered a falsy value, causing the right-hand operand to be returned.

The following values are considered falsy: `0`, `null`, empty list `[]`, empty dictionary `{}`, empty string `""`, or `false`.

In AYI `||` is left-associative, so `a || b || c` groups as `(a || b) || c`. Since `||` short-circuits and returns an operand, the first truthy value is returned; if all are falsy, the last operand is returned. See:

```ayi
var1 = null || false || 10
```

This expression evaluates to `10` if `null` and `false` are falsy.

## Complex Assignments

Beyond simple assignments, NeutronScript supports more advanced patterns for assigning values, which can make your code more concise and readable.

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

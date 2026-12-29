# Neutronscript Interpreter Variable

## Table of Contents

- [Neutronscript Interpreter Variable](#neutronscript-interpreter-variable)
  - [Table of Contents](#table-of-contents)
  - [Variable Overview](#variable-overview)
  - [Defining a variable](#defining-a-variable)
  - [Defining a data type to a variable](#defining-a-data-type-to-a-variable)
  - [Making a Expression](#making-a-expression)
  - [Making multiple variables in one line](#making-multiple-variables-in-one-line)
  - [Assignment Operators](#assignment-operators)
    - [Assignment](#assignment)
    - [Addition Assignment](#addition-assignment)
    - [Subtraction Assignment](#subtraction-assignment)
  - [Expression Operators](#expression-operators)
    - [Addition](#addition)
    - [Subtraction](#subtraction)
    - [Multiplication](#multiplication)
    - [Division](#division)
    - [Modulus](#modulus)
    - [Increment](#increment)
    - [Decrement](#decrement)
    - [Exponentiation](#exponentiation)
    - [Floor Division](#floor-division)
  - [Default Value](#default-value)
  - [Complex Assignments](#complex-assignments)
    - [Chained Assignments](#chained-assignments)
    - [Multiple Assignments with Complex Targets](#multiple-assignments-with-complex-targets)

## Variable Overview

Variables are used to store data in the interpreter. In Neutronscript, the variables are dynamicly typed, but you can optionally define a data type to a variable. To see all supported data types, see [Data Types Documentation](./DataTypes/index.md).

## Defining a variable

Variables are defined using the `=` operator.

```nnsp
var1 = 19
```

Look that you don't need to define a variable keyword, like `let`, `const`, etc.
Note that you can't define a variable with a name starting with a number, or with a special character. The variable name must start with a letter or an underscore.

## Defining a data type to a variable

You can define a data type to a variable using the `:` operator.

```nnsp
var1:int = 1
```

The variable "var1" is now a integer variable. If you try to assign a value that is not a integer, the interpreter will return an error.

```nnsp
var1:int = "1" !# will return an error
```

## Making a Expression

You can make a expression to a variable using the `=` operator.

```nnsp
var1 = 1 + 2 + (3 * 4)
```

The variable "var1" is now a integer variable. The expression is evaluated from left to right.

## Making multiple variables in one line

You can make multiple variables in one line using the `,` operator.

```nnsp
var1, var2 = 1, 2

print(var1) !# will return 1
print(var2) !# will return 2
```

## Assignment Operators

Assignment operators are used to assign a value to a variable. The most common assignment operator is `=`, but there are other assignment operators that can be used to perform operations on the variable and assign the result back to the variable.

### Assignment

The assignment operator `=` is used to assign a value to a variable.

```nnsp
var1 = 1
```

This will assign the value `1` to the variable "var1". If the variable "var1" already exists, its value will be updated to `1`. If it does not exist, it will be created with the value `1`.

### Addition Assignment

The addition assignment operator `+=` is used to add a value to a variable and assign the result back to the variable.

```nnsp
var1 = 1
var1 += 2
```

This will add `2` to the value of "var1", resulting in `3`. If "var1" does not exist, it will make error.

### Subtraction Assignment

The subtraction assignment operator `-=` is used to subtract a value from a variable and assign the result back to the variable.

```nnsp
var1 = 1
var1 -= 2
```

This will subtract `2` from the value of "var1", resulting in `-1`. If "var1" does not exist, it will make error.

## Expression Operators

Expression operators are used to make a expression to a variable.

### Addition

Addition is a operator that adds two values.

```nnsp
var1 = 1 + 2
```

This will return the integer `3`.

### Subtraction

Subtraction is a operator that subtracts two values.

```nnsp
var1 = 1 - 2
```

This will return the integer `-1`.

### Multiplication

Multiplication is a operator that multiplies two values.

```nnsp
var1 = 1 * 2
```

This will return the integer `2`.

### Division

Division is a operator that divides two values.

```nnsp
var1 = 1 / 2
```

This will return the float `0.5`.

### Modulus

Modulus is a operator that returns the remainder of a division.

```nnsp
var1 = 1 % 2
```

This will return the integer `1`.

### Increment

The increment operator increments (adds one to) its operand and returns the value before or after the increment, depending on where the operator is placed.
If used postfix, with operator after operand (for example, `x++`), the increment operator increments and returns the value before incrementing.
If used prefix, with operator before operand (for example, `++x`), the increment operator increments and returns the value after incrementing.

```nnsp
var1 = 1
var2 = var1++
```

This will return the integer `2` for "var1" and `1` for "var2".

```nnsp
var1 = 1
var2 = ++var1
```

This will return the integer `2` for "var1" and `2` for "var2".

### Decrement

The decrement operator decrements (subtracts one from) its operand and returns the value before or after the decrement, depending on where the operator is placed.
If used postfix, with operator after operand (for example, `x--`), the decrement operator decrements and returns the value before decrementing.
If used prefix, with operator before operand (for example, `--x`), the decrement operator decrements and returns the value after decrementing.

```nnsp
var1 = 1
var2 = var1--
```

This will return the integer `0` for "var1" and `1` for "var2".

```nnsp
var1 = 1
var2 = --var1
```

This will return the integer `0` for "var1" and `0` for "var2".

### Exponentiation

Exponentiation is a operator that raises a value to the power of another value.

```nnsp
var1 = 2 ** 3
```

This will return the integer `8`.

### Floor Division

Floor division is a operator that divides two values and returns the floor of the result.

```nnsp
var1 = 1 // 2
```

This will return the integer `0`.

## Default Value

Default value is a value that is used if a variable is not defined.

```nnsp
var1 = 10 || 1
```

This will return the integer `10` because 10 is not `null`, `0` or `None`. If the variable is `null`, `0` or `None`, the default value will be used.

```nnsp
var1 = null || 1
```

This will return the integer `1` because `null` is a default value.

## Complex Assignments

Beyond simple assignments, NeutronScript supports more advanced patterns for assigning values, which can make your code more concise and readable.

### Chained Assignments

Chained assignments allow you to directly modify nested data structures, such as lists within lists or dictionaries within lists.

**Example with nested lists:**

```nnsp
!# Define a 2x2 matrix
matrix = [[1, 2], [3, 4]]

!# Modify the element in the first row, second column
matrix[0][1] = 20

print(matrix) !# will return [[1, 20], [3, 4]]
```

**Example with dictionaries in a list:**

```nnsp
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

```nnsp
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

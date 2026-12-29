# Neutronscript Statements: loop

## Table of Contents

- [Neutronscript Statements: loop](#neutronscript-statements-loop)
  - [Table of Contents](#table-of-contents)
  - [loop Overview](#loop-overview)
  - [while](#while)
  - [for](#for)
    - [Multi-variable Assignment](#multi-variable-assignment)
  - [break](#break)
  - [List Comprehensions](#list-comprehensions)
    - [Basic Syntax](#basic-syntax)
    - [Conditional Filtering](#conditional-filtering)
    - [Conditional Transformation (Ternary Operator)](#conditional-transformation-ternary-operator)

## loop Overview

loop statement is a statement that allows you to execute a block of code multiple times.

## while

while is a statement that allows you to execute a block of code while a condition is true.

```nnsp
while[1 == 1][
    print("1 is equal to 1")
]
```

This will return "1 is equal to 1" and never stop because the condition is always true.

## for

for is a statement that allows you to execute a block of code a specific number of times or iterate over a list.

```nnsp
fruits = ["apple", "banana", "cherry"] 
for[x in fruits][ 
    print(x) 
] 

```

This will return "apple banana cherry".

### Multi-variable Assignment

The `for` loop also supports multi-variable assignment, which is useful for iterating over a list of lists or the key-value pairs of a dictionary.

```nnsp
data = [["a", 1], ["b", 2]]
for[key, value in data][
    print("key: ${key}, value: ${value}")
]

!# Using the .items() method on a dictionary
my_dict = {"a": 1, "b": 2}
for[key, value in my_dict.items()][
    print("key: ${key}, value: ${value}")
]
```

## break

break is a statement that allows you to stop the loop.

```nnsp
x = 1
y = 2
while[x < y][
    print(x)
    y = y + 2
    x = x + 1
    if[x == 10][
        break
    ]
]
```

This will return "1 2 3 4 5 6 7 8 9".

## List Comprehensions

List comprehensions are a concise and powerful feature for creating lists. They provide a shorter syntax to create a new list based on the values of an existing list or any other iterable.

### Basic Syntax

The basic syntax for a list comprehension is:

```nnsp
[for[<variable> in <iterable>][<expression>]]
```

Here's an example that creates a list of squares:

```nnsp
squares = [for[x in range(1, 6)][x * x]]
print(squares) !# will print [1, 4, 9, 16, 25]
```

### Conditional Filtering

You can add a conditional filter to a list comprehension to include only the items that satisfy a certain condition. The `if` statement is placed after the expression.

```nnsp
[for[<variable> in <iterable>][if[<condition>][<expression>]]]
```

For example, to create a list of even numbers from a range:

```nnsp
evens = [for[x in range(1, 11)][if[x % 2 == 0][x]]]
print(evens) !# will print [2, 4, 6, 8, 10]
```

If the condition is false, the item is simply omitted from the new list.

### Conditional Transformation (Ternary Operator)

You can also use a ternary `if/else` expression to transform the items in the list conditionally.

```nnsp
[for[<variable> in <iterable>][if[<condition>][<true_expression>], else[<false_expression>]]]
```

In this example, even numbers are multiplied by 10, while odd numbers are kept as they are:

```nnsp
transformed = [for[x in range(1, 6)][if[x % 2 == 0][x * 10], else[x]]]
print(transformed) !# will print [1, 20, 3, 40, 5]
```

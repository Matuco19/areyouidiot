# Neutronscript Statements: Compound Assignment

## Table of Contents

- [Neutronscript Statements: Compound Assignment](#neutronscript-statements-compound-assignment)
  - [Table of Contents](#table-of-contents)
  - [Compound Assignment Overview](#compound-assignment-overview)
  - [Addition Assignment (`+=`)](#addition-assignment-)
    - [Variables](#variables)
    - [Lists](#lists)
    - [Dictionaries](#dictionaries)
  - [Subtraction Assignment (`-=`)](#subtraction-assignment--)
    - [Variables](#variables-1)
    - [Lists](#lists-1)
    - [Dictionaries](#dictionaries-1)

## Compound Assignment Overview

Compound assignment operators are a shorthand way to perform an operation on a variable and assign the result back to the same variable.

## Addition Assignment (`+=`)

The `+=` operator adds the value of the right operand to a variable and assigns the result to the variable. It can be used with numbers, strings, lists, and dictionaries.

### Variables

```nnsp
x = 5
x += 3 !# x is now 8
print(x)

s = "hello"
s += " world" !# s is now "hello world"
print(s)
```

### Lists

```nnsp
my_list = [1, 2, 3]
my_list[1] += 5 !# my_list is now [1, 7, 3]
print(my_list)
```

### Dictionaries

```nnsp
my_dict = {"a": 10}
my_dict["a"] += 5 !# my_dict is now {"a": 15}
print(my_dict)
```

## Subtraction Assignment (`-=`)

The `-=` operator subtracts the value of the right operand from a variable and assigns the result to the variable. It can be used with numbers.

### Variables

```nnsp
x = 5
x -= 3 !# x is now 2
print(x)
```

### Lists

```nnsp
my_list = [1, 2, 3]
my_list[1] -= 5 !# my_list is now [1, -3, 3]
print(my_list)
```

### Dictionaries

```nnsp
my_dict = {"a": 10}
my_dict["a"] -= 5 !# my_dict is now {"a": 5}
print(my_dict)
```

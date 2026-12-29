# Neutronscript Interpreter Built-in: Input

## Input Overview

The `input` function is used to get input from the user.

## input()

```nnsp
var1 = input("Enter your name: ")
```

This will get the input from the user and return it as a string. But can be used with other types.

```nnsp
var2 = int(input("Enter your age: "))
```

This will get the input from the user and return it as an integer. See more of data types functions like `int()` in the [variable documentation](../variable.md).

Input can also be used with multiple variables.

```nnsp
x, y = input("Enter two nums: ").split()
```

This will get the input from the user and set `x` and `y` to the first and second values separated by whitespace respectively.
You can also use a different delimiter by passing it as an argument to the `split` method.

```nnsp
x, y = input("CSV: ").split(",")
```

This will get the input from the user and set `x` and `y` to the first and second values separated by a comma respectively.

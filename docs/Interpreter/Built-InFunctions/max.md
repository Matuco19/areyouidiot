# Neutronscript Interpreter Built-in: Max

## Max Overview

The `max` function returns the maximum value of two numbers or the maximum value of a list of numbers.

## max()

```nnsp
var1 = 1
var2 = 5
print(max(var1, var2)) !# will return 5
```

This will return the maximum value of the numbers `1` and `5` which is `5`.
Max also supports integer lists.

```nnsp
var1 = max([1, 2, 3, 4, 5])
var2 = max([-1, 21, 3])

print(var1) !# will return 5
print(var2) !# will return 21
```

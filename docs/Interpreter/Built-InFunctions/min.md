# Neutronscript Interpreter Built-in: Min

## Min Overview

The `min` function returns the minimum value of two numbers or the minimum value of a list of numbers.

## min()

```nnsp
var1 = 1
var2 = 5
print(min(var1, var2)) !# will return 1
```

This will return the minimum value of the numbers `1` and `5` which is `1`.
Min also supports integer lists.

```nnsp
var1 = min([1, 2, 3, 4, 5])
var2 = min([-1, 21, 3])

print(var1) !# will return 1
print(var2) !# will return -1
```

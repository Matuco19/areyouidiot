# NeutronScript Data Type: List

List is a sequence of values and can be defined using the `list` keyword.

```nnsp
var1:list = [1, 2, 3]
```

List data type can interact with some built-in functions like `range()`, `sum()`, `len()`, etc.

```nnsp
var1:list = range(1, 10) !# will return [1, 2, 3, 4, 5, 6, 7, 8, 9]
```

```nnsp
var1:list = range(4) !# will return [0, 1, 2, 3]

print(sum(var1)) !# will return 6
```

```nnsp
var1:list = len(range(1, 10)) !# will return 9
```

```nnsp
var1:list = [1, 2, 3]

print(var1[0]) !# will return 1
```

## List Multiplication

You can multiply a list by an integer to create a new list with repeated elements.

```nnsp
a = [1, 3] * 10
print(a) !# [1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3]

b = [2] * 10
print(b) !# [2, 2, 2, 2, 2, 2, 2, 2, 2, 2]
```

## Methods for List

### append()

You can use the `.append()` method to add a value to the list.

```nnsp
var1 = [1, 2, 3]

var1.append(4)

print(var1) !# will return [1, 2, 3, 4]
```

### remove()

You can use the `.remove()` method to remove a value from the list.

```nnsp
var1 = [1, 2, 3]

var1.remove(2)

print(var1) !# will return [1, 3]
```

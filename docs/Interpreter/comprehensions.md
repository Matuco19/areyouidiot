# areyou(an)idiot(?) List Comprehensions

List comprehensions create arrays by mapping or filtering values from an iterable. They use the same iterable values and target unpacking as `for` loops.

## Table of Contents

- [areyou(an)idiot(?) List Comprehensions](#areyouanidiot-list-comprehensions)
  - [Table of Contents](#table-of-contents)
  - [Syntax](#syntax)
  - [Mapping values](#mapping-values)
  - [Filtering values](#filtering-values)
  - [Targets and iterable values](#targets-and-iterable-values)
  - [Scope and evaluation](#scope-and-evaluation)

## Syntax

```ayi
[for[targets in iterable][body]]
```

The outer brackets make an array expression. The `for` header names one or more targets and an iterable. The body is an expression evaluated for each item.

## Mapping values

For each item, AYI evaluates the body and appends its value to the result array:

```ayi
numbers = [for[x in range(1, 5)][x]]
squares = [for[x in range(1, 5)][x * x]]
upper = [for[word in ["red", "blue"]][word.upper()]]

print(numbers) !# [1, 2, 3, 4]
print(squares) !# [1, 4, 9, 16]
print(upper)   !# ["RED", "BLUE"]
```

The result is an array. If the iterable has no items, the result is an empty array.

## Filtering values

Use a conditional expression without an `else` as the body to include only items whose condition is truthy. The then value is appended for matching items; other items are skipped:

```ayi
evens = [for[x in range(1, 10)][if[x % 2 == 0][x]]]
print(evens) !# [2, 4, 6, 8]
```

Use a conditional expression with `else` to map each item to one of two values. This form does not filter items:

```ayi
labels = [for[x in range(1, 5)][if[x % 2 == 0]["even"], else["odd"]]]
print(labels) !# ["odd", "even", "odd", "even"]
```

See [Language Syntax](syntax.md#conditional-expressions) for conditional expression behavior.

## Targets and iterable values

The target list follows `for` loop rules. It can contain multiple names to unpack each item, and a target can have a type annotation:

```ayi
pairs = [[1, "one"], [2, "two"]]
names = [for[number:i64, word:str in pairs][word]]
print(names) !# ["one", "two"]
```

Arrays yield their items, strings yield characters, and dictionaries yield keys. Any other supported iterable can also be used, including values returned by `enumerate` and `zip`. An item that cannot be unpacked into the requested targets raises a runtime error.

## Scope and evaluation

The iterable expression is evaluated once. Each iteration assigns its item to the comprehension targets and evaluates the body. Target names live in the comprehension local scope and do not overwrite names in the surrounding scope. Comprehensions can be nested:

```ayi
x = 99
rows = [for[n in range(1, 4)][[for[m in range(1, 4)][n * m]]]]
print(x)    !# 99
print(rows) !# [[1, 2, 3], [2, 4, 6], [3, 6, 9]]
```

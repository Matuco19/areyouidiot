# areyou(an)idiot(?) Slicing

Slicing selects a sequence of elements from an array or string. AYI uses Python-style `start:stop:step` syntax. The start index is included, the stop index is excluded, and the step controls the distance and direction between selected elements.

## Table of Contents

- [areyou(an)idiot(?) Slicing](#areyouanidiot-slicing)
  - [Table of Contents](#table-of-contents)
  - [Syntax](#syntax)
  - [Slice arrays](#slice-arrays)
  - [Slice strings](#slice-strings)
  - [Edge cases](#edge-cases)


## Syntax

```ayi
sequence[start:stop:step]
```

Each part is optional:

- `start` is the first index to consider. For a positive step, it defaults to the beginning. For a negative step, it defaults to the last element.
- `stop` is the boundary where slicing stops, and is not included. For a positive step, it defaults to the sequence length. For a negative step, it defaults just before the first element.
- `step` is the distance between selected indices. It defaults to `1`. A negative step walks backwards; a step of `0` is an error.

You can omit any part while keeping the colons that separate it. For example, `items[:5]`, `items[3:]`, `items[::2]`, and `items[1:8:2]` are valid slices.

Slice indices and steps must be integers or `null`. A `null` part behaves like an omitted part. A bigint is accepted when it fits in the supported index range. Other types and out-of-range bigints raise runtime errors. Bounds outside the sequence are clamped rather than causing an indexing error.

## Slice arrays

An array slice returns a new array containing the selected values:

```ayi
numbers = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10]

middle = numbers[2:5]
print(middle) !# [3, 4, 5]

first_three = numbers[:3]
print(first_three) !# [1, 2, 3]

from_sixth = numbers[5:]
print(from_sixth) !# [6, 7, 8, 9, 10]

every_other = numbers[::2]
print(every_other) !# [1, 3, 5, 7, 9]
```

Use a negative step to walk backwards:

```ayi
reversed_numbers = numbers[::-1]
print(reversed_numbers) !# [10, 9, 8, 7, 6, 5, 4, 3, 2, 1]

backwards = numbers[7:3:-1]
print(backwards) !# [8, 7, 6, 5]
```

The result is a new array. Changing the slice positions does not change the original array positions, although values inside the array are copied as values (mutable values can still refer to the same underlying object). Slice assignment is not supported yet.

## Slice strings

String slices return substrings. String indices count Unicode scalar values, so a multi-byte UTF-8 character counts as one position:

```ayi
text = "Hello, AYI!"

print(text[7:10]) !# AYI
print(text[:5])   !# Hello
print(text[7:])   !# AYI!
print(text[::-1]) !# !IYA ,olleH
```

Strings are immutable. Slicing creates a new string and cannot be used as an assignment target.

## Edge cases

An omitted `step` is `1`; it is not inferred from the direction of `start` and `stop`. To slice backwards, provide a negative step explicitly. A zero step raises a catchable runtime error:

```ayi
numbers = [1, 2, 3]
print(numbers[2:0:-1]) !# [3, 2]
print(numbers[0:3:0])  !# runtime error: slice step cannot be zero
```

If the start and stop do not select any positions in the direction of the step, the result is an empty array or string. Slices are supported for arrays and strings; other values raise a runtime error when sliced.

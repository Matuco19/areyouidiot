# Slicing

NeutronScript supports Python-style slicing for lists and strings, providing a concise and powerful way to work with subsequences. Slicing allows you to extract portions of a sequence by specifying a start, stop, and optional step value.

## Syntax

The basic syntax for slicing is `sequence[start:stop:step]`, where:

- `start`: The index where the slice begins (inclusive). If omitted, it defaults to the beginning of the sequence.
- `stop`: The index where the slice ends (exclusive). If omitted, it defaults to the end of the sequence.
- `step`: The amount to increment between indices. If omitted, it defaults to `1`. A negative step value can be used to reverse the sequence.

## Slicing Lists

You can use slicing to get sublists, reverse lists, or get elements at specific intervals.

### List Examples

```nnsp
list = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10]

!# Get elements from index 2 up to (but not including) index 5
sublist = list[2:5]
print(sublist) !# Output: [3, 4, 5]

!# Get elements from the beginning up to index 3
first_three = list[:3]
print(first_three) !# Output: [1, 2, 3]

!# Get elements from index 5 to the end
from_five = list[5:]
print(from_five) !# Output: [6, 7, 8, 9, 10]

!# Get every second element
every_other = list[::2]
print(every_other) !# Output: [1, 3, 5, 7, 9]

!# Reverse the list
reversed_list = list[::-1]
print(reversed_list) !# Output: [10, 9, 8, 7, 6, 5, 4, 3, 2, 1]

!# Get elements from index 7 down to index 3, stepping backwards
reverse_sublist = list[7:3:-1]
print(reverse_sublist) !# Output: [8, 7, 6, 5]
```

## Slicing Strings

Slicing works similarly for strings, allowing you to extract substrings.

### String Examples

```nnsp
text = "Hello, NeutronScript!"

!# Get a substring from index 7 to 13
substring = text[7:14]
print(substring) !# Output: "Neutron"

!# Get the first five characters
first_five = text[:5]
print(first_five) !# Output: "Hello"

!# Get the string from index 7 onwards
script = text[7:]
print(script) !# Output: "NeutronScript!"

!# Reverse the string
reversed_text = text[::-1]
print(reversed_text) !# Output: "!tpircSnortueN ,olleH"
```

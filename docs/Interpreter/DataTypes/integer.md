# NeutronScript Data Type: Integer

Integer is a immutable whole number and can be defined using the `int` keyword.

```nnsp
var1:int = 123
```

## Visual Separators

To improve readability, you can use underscores (`_`) as visual separators within integer literals. These separators are ignored by the interpreter and do not affect the numeric value.

```nnsp
large_number = 1_000_000  !# Parsed as 1000000
another_example = 1_234_567

!# Underscores can be used in hexadecimal numbers as well
hex_value = 0xDEAD_BEEF
```

## Hexadecimal Representation

Hexadecimal is a base-16 number system that is represented using the `0x` prefix. It is treated as an integer data type.

```nnsp
x = 0x10
print(x) !# 16
```

Hexadecimal numbers can be converted to their decimal equivalents.

```nnsp
h = 0x1A
print(h) !# 26
```

Hexadecimal numbers are immutable and support all standard integer operations.

```nnsp
a = 0x1A     !# 26 decimal
b = 0xFF     !# 255 decimal
c = 0x00     !# 0 decimal

x = 0x10 + 0x10         !# 16 + 16 = 32
y = 0xFF - 0x01         !# 255 - 1 = 254
z = 0x0A * 0x0A        !# 10 * 10 = 100
w = 0x64 // 0x02        !# 100 // 2 = 50
mod = 0xF % 0x5           !# 15 % 5 = 0
```

You can also compare hexadecimal numbers:

```nnsp
if[0x1A > 0x10][
    print("0x1A is greater than 0x10") !# This will print
],else[
    print("0x1A is not greater than 0x10")
]
```

And you can convert base-10 integers to hexadecimal:

```nnsp
var1:int = 123
var2:int = hex(var1) !# '0x7b'
```

## hex()

`hex()` is a built-in function that converts an integer into its hexadecimal string representation.

```nnsp
var1:int = 123
var2:str = hex(var1) !# '0x7b'
```

## int()

int() is a function that converts a value to a integer. This can manipulate a integer and change their base.

```nnsp
var1:int = int("123")
```

This will return the integer `123`. But if you pass a base, the function will return the integer in the specified base.

```nnsp
var1:int = int("123", 16)
```

This will return the integer `123` in base `16`. The base is optional, if you don't pass any, the default base is `10`.
The minimum base is `2` and the maximum base is `36`. So if you pass a base outside of this range, the function will return an error.

```nnsp
var1:int = int("123", 37) !# will return an error
```

# NeutronScript Data Type: Float

Float is a floating point number and can be defined using the `float` keyword.

```nnsp
var1:float = 123.456
```

## Visual Separators

To improve readability, you can use underscores (`_`) as visual separators within float literals. These separators are ignored by the interpreter and do not affect the numeric value.

```nnsp
large_float = 1_000_000.5  !# Parsed as 1000000.5
another_example = 1_234.567_890

!# Underscores can also be used in the exponent part
scientific_notation = 1.23e_4_0
```

## float()

float() is a function that converts a value to a float.

```nnsp
var1:float = float("123.456")
```

## Cientific Notation

NeutronScript supports scientific notation for floats, allowing you to represent very large or very small numbers in a more compact form. You can use the `e` or `E` character to denote the exponent.

```nnsp
var1:float = 1.23e4  !# 1.23 * 10^4
var2:float = 5.67E-8  !# 5.67 * 10^-8
```

This notation is particularly useful for representing numbers that are too large or too small to be conveniently expressed in decimal form. The `e` or `E` indicates the power of 10 by which the number should be multiplied.
The notation is case-insensitive, so both `e` and `E` can be used interchangeably. And the exponent can be positive or negative, allowing for both large and small values to be represented easily.

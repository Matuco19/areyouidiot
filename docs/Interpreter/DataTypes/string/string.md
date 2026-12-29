# NeutronScript Data Type: String

String is a sequence of characters, can be defined using double quotes or template literals. All of these are valid to make a multiple line string.

```nnsp
var1:str = "Hello, World!"

var2:str = "
Hello,
World!
"

var3:str = `
Hello,
World!
`
```

Strings can be interpolated using the `${}` operator.

```nnsp
var1:str = "World"
var2:str = "Hello, ${var1}!"
```

This will return the string `"Hello, World!"`. Interpolation can be used by double quotes or template literals, this no make any difference.
The interpolation key can be ignored if you put `\` before the `${}` operator.

```nnsp
var1:str = "World"
var2:str = "Hello, \${var1}!"
```

This will return the string `"Hello, ${var1}!"`.

Strings can be indexed using the `[]` operator.

```nnsp
var1 = "Hello, World!"
print(var1[0]) !# 'H'
print(var1[7]) !# 'W'
```

## String Formatting

NeutronScript supports advanced string formatting options within interpolated strings, similar to Python's f-strings. This allows you to control the presentation of values.

The format specifier is introduced by a colon `:` after the expression in an interpolated string.

### Alignment and Fill

You can align values within a specified width using the alignment operators:

- `<`: Left-aligns the value (default for most types).
- `>`: Right-aligns the value (default for numbers).
- `^`: Centers the value.
- `=`: Places the padding after the sign (for numbers).

You can also specify a fill character to be used for padding.

```nnsp
print("|${42:<5}|")   !# '|42   |'
print("|${42:>5}|")   !# '|   42|'
print("|${42:^5}|")   !# '| 42  |'
print("|${-42:=5}|")  !# '|-  42|'
print("|${42:*>5}|")  !# '|***42|'
```

### Number Formatting

You can format numbers in various ways.

#### Alternate Form

The `#` option enables the "alternate form" for formatting.
For integers, it adds the `0x`, `0b`, or `0o` prefix for hexadecimal, binary, and octal formats.
For floats, it ensures that a decimal point is always present.

```nnsp
print("${42:#x}")   !# '0x2a'
print("${3.0:#f}")  !# '3.000000'
```

#### Zero-Padding

The `0` option enables zero-padding for numeric types. This is equivalent to a fill character of `0` with an alignment of `=`.

```nnsp
print("${42:05}")   !# '00042'
```

#### Thousands Separator

You can use `,` or `_` as a thousands separator for large numbers.

```nnsp
print("${1000000:,}")  !# '1,000,000'
print("${1000000:_}")  !# '1_000_000'
```

### Precision

You can control the precision of floating-point numbers and the length of strings.

#### Float Precision

For floating-point numbers, you can specify the number of digits after the decimal point.

```nnsp
score = 95.55555
print("Score: ${score:.2f}") !# 'Score: 95.56'
```

#### String Precision

For strings, you can specify the maximum number of characters to be used.

```nnsp
print("|${'abcdef':.3}|")  !# '|abc|'
```

## Methods for String

### split()

You can use the `.split()` method to split a string into a list.

```nnsp
var1 = "Hello, World!"

var2 = var1.split(",")

print(var2) !# will return ["Hello", " World!"]
```

This also works with input() function. See [input() Documentation](./Built-InFunctions/input.md) for more information.

### replace()

You can use the `.replace()` method to replace a substring in a string with another substring.

```nnsp
var1 = "Hello, World!"
var2 = var1.replace("World", "NeutronScript")

print(var2) !# will return "Hello, NeutronScript!"
```

### startsWith()

You can use the `.startsWith()` method to check if a string starts with a specific substring.

```nnsp
var1 = "Hello, World!"
var2 = var1.startsWith("Hello")

print(var2) !# will return true
```

### capitalize()

You can use the `.capitalize()` method to capitalize the first letter of a string.

```nnsp
var1 = "hello, world!"
var2 = var1.capitalize()

print(var2) !# will return "Hello, world!"
```

### center()

You can use the `.center()` method to center a string within a specified width.

```nnsp
var1 = "Hello"
var2 = var1.center(10)

print(var2) !# will return "  Hello   "
```

### lower()

You can use the `.lower()` method to convert a string to lowercase.

```nnsp
var1 = "Hello, World!"
var2 = var1.lower()

print(var2) !# will return "hello, world!"
```

### upper()

You can use the `.upper()` method to convert a string to uppercase.

```nnsp
var1 = "Hello, World!"
var2 = var1.upper()
print(var2) !# will return "HELLO, WORLD!"
```

### strip()

You can use the `.strip()` method to remove leading and trailing whitespace from a string.

```nnsp
var1 = "   Hello, World!   "
var2 = var1.strip()

print(var2) !# will return "Hello, World!"
```

### removePrefix()

You can use the `.removePrefix()` method to remove a specified prefix from a string.

```nnsp
var1 = "Hello, World!"
var2 = var1.removePrefix("Hello, ")

print(var2) !# will return "World!"
```

### removeSuffix()

You can use the `.removeSuffix()` method to remove a specified suffix from a string.

```nnsp
var1 = "Hello, World!"
var2 = var1.removeSuffix(", World!")

print(var2) !# will return "Hello"
```

### isDecimal()

You can use the `.isDecimal()` method to check if a string is a valid decimal number.

```nnsp
var1 = "123.45"
var2 = var1.isDecimal()

print(var2) !# will return true
```

### isUpper()

You can use the `.isUpper()` method to check if a string is in uppercase.

```nnsp
var1 = "HELLO, WORLD!"
var2 = var1.isUpper()

print(var2) !# will return true
```

### isLower()

You can use the `.isLower()` method to check if a string is in lowercase.

```nnsp
var1 = "hello, world!"
var2 = var1.isLower()

print(var2) !# will return true
```

### isNumeric()

You can use the `.isNumeric()` method to check if a string is numeric.

```nnsp
var1 = "12345"
var2 = var1.isNumeric()

print(var2) !# will return true
```

### join()

You can use the `.join()` method to join a list of strings into a single string.

```nnsp
var1 = "Hello"
var2 = var1.join(["World!"])

print(var2) !# will return "HelloWorld!"
```

## str()

str() is a function that converts a value to a string. This can manipulate a string and change encoding and errors.

```nnsp
var1:str = str("Hello, World!", "utf-8", "ignore")
```

The encoding and errors are optional, if you don't pass any, the default encoding is `utf-8` and the default errors is `strict`.
All possible encodings to this function are:

- `utf-8`
- `utf-16`
- `utf-32`
- `ascii`
- `latin1` or `iso-8859-1`

And all possible errors to this function are:

- `strict`
- `ignore`
- `replace`

## strPtr()

strPtr() is a function that converts a value to a string pointer.

```nnsp
var1 = strPtr("Hello, World!")
```

This is useful to pass a string to a function that expects a string pointer.

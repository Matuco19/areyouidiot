# Neutronscript Interpreter Escape Sequences

## Table of Contents

- [Neutronscript Interpreter Escape Sequences](#neutronscript-interpreter-escape-sequences)
  - [Table of Contents](#table-of-contents)
  - [Escape Sequences Overview](#escape-sequences-overview)
  - [Escape Sequences in Neutronscript](#escape-sequences-in-neutronscript)
    - [Newline Character](#newline-character)
      - [Example](#example)
    - [Tab Character](#tab-character)
      - [Example](#example-1)
    - [Backspace Character](#backspace-character)
      - [Example](#example-2)
    - [Bell Character](#bell-character)
      - [Example](#example-3)
    - [Carriage Return Character](#carriage-return-character)
      - [Example](#example-4)
    - [Null Character](#null-character)
      - [Example](#example-5)
    - [Double Quote and Backslash](#double-quote-and-backslash)
      - [Example](#example-6)
    - [Unicode Character](#unicode-character)
      - [Example](#example-7)
    - [Interpolated Strings with Escape Sequences](#interpolated-strings-with-escape-sequences)
      - [Example](#example-8)

## Escape Sequences Overview

Escape sequences are special characters used in strings to represent certain whitespace or control characters.

## Escape Sequences in Neutronscript

Neutronscript supports several escape sequences within strings, allowing for formatted output and special character representation. Here are some common escape sequences:

- `\n`: Newline
- `\t`: Tab
- `\b`: Backspace
- `\a`: Bell (alert)
- `\r`: Carriage return
- `\0`: Null character
- `\"`: Double quote
- `\\`: Backslash
- `\uXXXX`: Unicode character (where `XXXX` is the Unicode code point)

### Newline Character

The newline character (`\n`) is used to represent the end of a line of text and the beginning of a new one. In Neutronscript, it can be used within strings to create multi-line output.

#### Example

```nnsp
print("Hello, World!\nWelcome to Neutronscript.")
```

### Tab Character

The tab character (`\t`) is used to represent horizontal tabulation in text. In Neutronscript, it can be used to create indentation or align text within strings.

#### Example

```nnsp
print("Hello,\tWorld!")
print("Column1\tColumn2\tColumn3")
print("Data1\tData2\tData3")
```

### Backspace Character

The backspace character (`\b`) is used to represent the deletion of the previous character in text. In Neutronscript, it can be used to create effects like overwriting text.

#### Example

```nnsp
print("Hello, World!\b!")
print("This will overwrite the last character\b")
```

### Bell Character

The bell character (`\a`) is used to trigger an alert sound in the terminal. In Neutronscript, it can be used to notify the user of an event or error.

#### Example

```nnsp
print("This will trigger an alert sound\a")
```

### Carriage Return Character

The carriage return character (`\r`) is used to move the cursor back to the beginning of the line without advancing to the next line. In Neutronscript, it can be used to overwrite the current line.

#### Example

```nnsp
print("Hello, World!\rNeutronscript.")
```

### Null Character

The null character (`\0`) is used to represent the end of a string in Neutronscript. It can be useful for string manipulation and termination.

#### Example

```nnsp
print("Hello, World!\0")
```

### Double Quote and Backslash

The double quote (`\"`) and backslash (`\\`) escape sequences are used to include these characters in strings without terminating the string or causing syntax errors. They are particularly useful when you need to include quotes or backslashes in your output.

#### Example

```nnsp
print("This is a double quote: \" and this is a backslash: \\")
```

### Unicode Character

The Unicode character escape sequence (`\uXXXX`) is used to represent Unicode characters in Neutronscript strings. The `XXXX` is a 4-digit hexadecimal code point that corresponds to the desired Unicode character.

#### Example

```nnsp
print("This is a Unicode character: \u03A9")  !# Prints: This is a Unicode character: Ω
print("Unicode heart: \u2665")  !# Prints: Unicode heart: ♥
```

### Interpolated Strings with Escape Sequences

In Neutronscript, you can use escape sequences within interpolated strings. This allows for dynamic content generation while still including special characters.

#### Example

```nnsp
name = "World"
print("Hello, \nWelcome to Neutronscript, ${name}!")
```

# Neutronscript Interpreter ANSI Codes

## Table of Contents

- [Neutronscript Interpreter ANSI Codes](#neutronscript-interpreter-ansi-codes)
  - [Table of Contents](#table-of-contents)
  - [ANSI Codes Overview](#ansi-codes-overview)
  - [ANSI Code Definition](#ansi-code-definition)
    - [Example of ANSI Codes in NeutronScript](#example-of-ansi-codes-in-neutronscript)

## ANSI Codes Overview

ANSI codes are used to control text formatting in the terminal.

## ANSI Code Definition

NeutronScript supports hexadecimal escape codes and unicode characters for colored output in the print function. The ANSI codes can be used to change text color, background color, and other text attributes.
The reason to don't use octals is that can lead to confusion and errors, as octal representation is less common and can be misinterpreted.
The ANSI escape codes will deprecated the `markedup` built-in module in the future, so you should use the `print` function with ANSI escape codes instead.

### Example of ANSI Codes in NeutronScript

```nnsp
print("\x1b[31mRed\x1b[0m")  !# Red text
print("\x1b[32mGreen\x1b[0m")  !# Green text
print("\x1b[1;34mBlue Bold\x1b[0m")  !# Blue bold text
```

You can use these codes in the `print` function to format your output in the terminal. The `\x1b` sequence is the escape character, followed by the formatting code and ending with `m`. The `\x1b[0m` resets the formatting back to normal.
Note that we used hexadecimal escape codes (`\x1b`) for the escape character in this example, which is more readable and less error-prone than octal codes. But you can also use unicode characters for the same purpose, like `\u{...}` for the escape character.

```nnsp
print("\u{1b}[31mRed\u{1b}[0m")
print("\u{1b}[32mGreen\u{1b}[0m")
print("\u{1b}[1;34mBlue Bold\u{1b}[0m")
```

This will produce the same output as the previous example, but using unicode characters instead of hexadecimal escape codes.

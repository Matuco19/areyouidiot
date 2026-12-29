# ANSI Terminal Formatting

ANSI escape sequences can ask a terminal to change text color, background color, or other display attributes. AYI put the escape character and the sequence in a string, then write the string with `print` or another output function. A terminal that supports the sequence applies the formatting.

## Table of Contents

- [ANSI Terminal Formatting](#ansi-terminal-formatting)
  - [Table of Contents](#table-of-contents)
  - [Write the escape character](#write-the-escape-character)
  - [Set text and background colors](#set-text-and-background-colors)
  - [Reset formatting](#reset-formatting)
  - [Terminal support](#terminal-support)

## Write the escape character

An ANSI sequence usually starts with the ESC control character (U+001B), followed by `[` and a command. For Select Graphic Rendition (SGR) formatting, the sequence ends with `m`.

AYI strings can include ESC in several ways:

| AYI string escape | Meaning |
|---|---|
| `\x1b` | Hexadecimal escape for U+001B; exactly two hex digits follow `\x`. |
| `\u{1b}` | Braced Unicode escape for U+001B. |
| `\u001b` | Four-digit Unicode escape for U+001B. |
| `\e` | Short escape for U+001B. |

For example, `"\x1b[31m"` contains the ESC character followed by `[31m`. AYI does not support octal string escapes.

## Set text and background colors

Common SGR parameters include `31` for red text, `32` for green text, `34` for blue text, and `1` for bold text. Separate multiple parameters with semicolons:

```ayi
print("\x1b[31mRed text\x1b[0m")
print("\x1b[32mGreen text\x1b[0m")
print("\x1b[1;34mBold blue text\x1b[0m")
```

Common background parameters are `40` through `47`; for example, `41` selects a red background. A sequence can combine foreground, background, and style parameters:

```ayi
print("\x1b[1;37;41mBold white text on red\x1b[0m")
```

## Reset formatting

The SGR parameter `0` resets formatting to the terminal default. Include `\x1b[0m` after formatted text so later output does not inherit the style:

```ayi
print("\x1b[31mwarning\x1b[0m: check the input")
```

The reset returns to the terminal configured defaults; it does not guarantee a particular text or background color.

## Terminal support

Terminals, IDE consoles, log collectors, and redirected output may support different sequences or show the escape characters literally. AYI does not automatically detect terminal capabilities or remove color codes when output is redirected.

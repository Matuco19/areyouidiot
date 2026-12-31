# AYI Docs: Built-In Modules: os: stdin.isAtty

This function allows you to check if the standard input stream is connected to a TTY.

## stdin.isAtty

```ayi
stdin.isAtty()
```

## Example

```ayi
import:os

if[os.stdin.isAtty()][
    print("stdin is a TTY")
], else[
    print("stdin is not a TTY")
]
```

This will check if the standard input stream is connected to a TTY and return a boolean value.

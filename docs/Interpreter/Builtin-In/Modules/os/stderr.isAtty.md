# AYI Docs: Built-In Modules: os: stderr.isAtty

Checks whether the standard error is connected to a terminal (TTY).

## stderr.isAtty

```ayi
stderr.isAtty()
```

## Example

```ayi
import:os

print(os.stderr.isAtty())
```

This will check if the standard error is a terminal (tty) and return a boolean value.

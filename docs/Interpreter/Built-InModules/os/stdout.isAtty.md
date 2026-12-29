# AYI Docs: Built-In Modules: os: stdout.isAtty

This function allows you to check if the standard output is a terminal (tty).

## stdout.isAtty

```ayi
stdout.isAtty()
```

## Example

```ayi
import:os

print("Is stdout a tty? ", os.stdout.isAtty())
```

This will check if the standard output is a terminal (tty) and return a boolean value.

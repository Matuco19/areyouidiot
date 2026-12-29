# NeutronScript Docs: Built-In Modules: os: stdout.isAtty

This function allows you to check if the standard output is a terminal (tty).

## Example

```nnsp
import:os

print("Is stdout a tty? ", os.stdout.isatty())
```

This will check if the standard output is a terminal (tty) and return a boolean value.

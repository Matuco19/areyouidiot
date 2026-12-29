# AYI Docs: Built-In Modules: os: stdout.flush

This function allows you to flush the standard output (stdout).

## stdout.flush

```ayi
stdout.flush()
```

## Example

```ayi
import:os

os.stdout.flush()
```

This will flush the standard output buffer, ensuring that all output is written to the console.
This is useful when you want to make sure that all output has been printed, especially when using `os.stdout.write()` or `os.stdout.writelines()`, which may buffer output for performance reasons.

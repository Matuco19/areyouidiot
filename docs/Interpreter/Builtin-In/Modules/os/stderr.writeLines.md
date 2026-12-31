# AYI Docs: Built-In Modules: os: stderr.writeLines

This function allows you to write multiple strings to the standard error (stderr).

## stderr.writeLines

```ayi
stderr.writeLines(content: list)
```

## Example

```ayi
import:os

os.stderr.writeLines(["An error occurred.\n", "Please try again.\n"])
```

This will print multiple lines to the standard error.

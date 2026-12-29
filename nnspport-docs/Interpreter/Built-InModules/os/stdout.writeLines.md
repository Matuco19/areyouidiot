# AYI Docs: Built-In Modules: os: stdout.writeLines

This function allows you to write multiple strings to the standard output (stdout).

## stdout.writeLines

```ayi
stdout.writeLines(content: list)
```

## Example

```ayi
import:os

os.stdout.writeLines(["This is a test\\n", "of the writeLines function.\\n"])
os.stdout.flush()
```

This will print multiple lines to the console.

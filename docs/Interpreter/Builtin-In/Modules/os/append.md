# AYI Docs: Built-In Modules: os: append

Appends the displayed value to a file, creating the file if it does not exist.

## append

```ayi
append(path: str, content: any)
```

## Example

```ayi
import:os

os.append("file.txt", "Hello, world!\n")
```

This will append "Hello, world!" to the file, creating it if it does not exist.

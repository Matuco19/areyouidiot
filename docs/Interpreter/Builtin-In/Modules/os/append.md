# AYI Docs: Built-In Modules: os: append

This function allows you to append content to a file.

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

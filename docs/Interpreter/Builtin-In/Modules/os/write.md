# AYI Docs: Built-In Modules: os: write

Writes the displayed value to a file, replacing its existing contents.

## write

```ayi
write(path: str, content: any)
```

## Example

```ayi
import:os

os.write("file.txt", "Hello, world!")
```

This will write "Hello, world!" to the file.

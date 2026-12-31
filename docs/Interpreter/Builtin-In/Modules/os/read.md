# AYI Docs: Built-In Modules: os: read

Reads a file and returns its contents as a string. Invalid UTF-8 bytes are replaced.

## read

```ayi
read(path: str)
```

## Example

```ayi
import:os

print(os.read("file.txt"))
```

This will print the contents of the file.

# AYI Docs: Built-In Modules: os: abspath

Returns the absolute form of a path. Existing paths are canonicalized when possible.

## abspath

```ayi
abspath(path: str)
```

## Example

```ayi
import:os

print(os.abspath("file.txt"))
```

This will print the absolute path.

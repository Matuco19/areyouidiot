# AYI Docs: Built-In Modules: paths: exists

[NON-EXISTENT]

This function checks if a file or directory exists.

## exists

```ayi
paths.exists(path)
```

## Example

```ayi
print(paths.exists("./example.txt"))
```

This will print `true` if the file "example.txt" exists, or `false` if it does not. If the path is a directory, it will return `true` if the directory exists, or `false` if it does not.

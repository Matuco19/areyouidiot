# NeutronScript Docs: Built-In Modules: paths: exists

This function checks if a file or directory exists.

## exists

```nnsp
paths.exists(path)
```

## Example

```nnsp
print(paths.exists("./example.txt"))
```

This will print `true` if the file "example.txt" exists, or `false` if it does not. If the path is a directory, it will return `true` if the directory exists, or `false` if it does not.

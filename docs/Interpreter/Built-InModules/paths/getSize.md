# NeutronScript Docs: Built-In Modules: paths: getSize

This function allows you to get the size in bytes of a file.

## getSize

```nnsp
paths.getSize(path)
```

## Example

```nnsp
print(paths.getSize("example.txt"))
```

This will print the size of the file "example.txt" in bytes. If the file does not exist, it will raise an error.

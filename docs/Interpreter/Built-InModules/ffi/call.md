# AYI Docs: Built-In Modules: ffi: call

[NON-EXISTENT]

This module allows you to call a function from a shared library.

## call

```ayi
ffi.call(function_name, ...args)
```

This will call the function with the given name and arguments of the loaded file.

## Example

```ayi
import:ffi
file = ffi.load("path/to/ffi/file.rs")

file.call("function_name", 1, 2, 3)
```

This will call the `function_name` function with the arguments `1`, `2`, and `3`.

## Return Value

This will return the return value of the function defined in the loaded file.

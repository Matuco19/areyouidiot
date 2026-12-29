# NeutronScript Docs: Built-In Modules: ffi: load

This module allows you to load a shared library.

## load

```nnsp
ffi.load(path)
```

This will load the shared library at the given path.

## Example

```nnsp
import:ffi

ffi.load("path/to/ffi/file.rs")
```

This will load the `file.rs` file as a shared library.
You can load a rust or js file.

## Return Value

This return the necessary functions to call in `ffi.call()`

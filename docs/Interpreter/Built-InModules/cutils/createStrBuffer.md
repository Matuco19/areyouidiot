# NeutronScript Docs: Built-In Modules: cutils: createStrBuffer

This module provides utilities for working with strings and buffers.

## createStrBuffer

```nnsp
cutils.createStrBuffer(size)
```

This will create a new string buffer of the given size.

## Example

```nnsp
import:cutils
buffer = cutils.createStrBuffer(1024)
```

This will create a new string buffer with a size of 1024 bytes. This buffer can be used to store strings or other data that requires a fixed-size memory allocation, allowing for efficient manipulation and access to string data in a C-style format. This is particularly useful when interfacing with C libraries or functions that require string buffers.

# NeutronScript Docs: Built-In Modules: cutils: sizeOf

This module provides utilities for working with sizes of different types.

## sizeOf

```nnsp
cutils.sizeOf(type)
```

This will return the size of the specified type in bytes.

## Example

```nnsp
import:cutils
size = cutils.sizeOf("cChar")
```

This will return the size of a C-style character in bytes.
This is useful for determining the size of data structures and buffers when working with C-style data types, allowing for proper memory allocation and management in NeutronScript.

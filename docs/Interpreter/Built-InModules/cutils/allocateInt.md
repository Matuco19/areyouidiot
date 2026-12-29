# AYI Docs: Built-In Modules: cutils: allocateInt

[NON-EXISTENT]

This function provides utilities for allocating memory buffers specifically for integers.

## allocateInt

```ayi
cutils.allocateInt(size)
```

This will allocate a memory buffer of the specified size for integers.

## Example

```ayi
import:cutils
buffer = cutils.allocateInt(1024)
```

This will allocate a memory buffer of 1024 bytes for integers.
This is useful for creating raw memory buffers that can be used for low-level operations, such as interfacing with C libraries or handling binary data.

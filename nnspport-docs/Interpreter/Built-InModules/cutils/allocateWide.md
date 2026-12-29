# AYI Docs: Built-In Modules: cutils: allocateWide

[NON-EXISTENT]

This function provides utilities for allocating memory buffers specifically for wide characters (UTF-16).

## allocateWide

```ayi
cutils.allocateWide(size)
```

This will allocate a memory buffer of the specified size for wide characters (UTF-16).

## Example

```ayi
import:cutils
buffer = cutils.allocateWide(1024)
```

This will allocate a memory buffer of 1024 bytes for wide characters (UTF-16).
This is useful for creating raw memory buffers that can be used for low-level operations, such as interfacing with C libraries or handling binary data.

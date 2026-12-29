# NeutronScript Docs: Built-In Modules: cutils: allocate

This function provides utilities for allocating memory buffers of various types.

## allocate

```nnsp
cutils.allocate(size)
```

This will allocate a memory buffer of the specified size.

## Example

```nnsp
import:cutils
buffer = cutils.allocate(1024)
```

This will allocate a memory buffer of 1024 bytes.

This is useful for creating raw memory buffers that can be used for low-level operations, such as interfacing with C libraries or handling binary data.

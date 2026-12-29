# AYI Docs: Built-In Modules: cutils: cast

[NON-EXISTENT]

This module provides utilities for working with casting values between different types.

## cast

```ayi
cutils.cast(value, target_type)
```

This will cast the given value to the specified target type.

## Example

```ayi
import:cutils
buffer = cutils.cast("Hello, world!", "cChar")
```

This will create a new C-style character with the value of "Hello, world!".
This is useful for converting values to a specific type that is compatible with C-style data structures, allowing for interoperability with C libraries and functions that expect data in a specific format.

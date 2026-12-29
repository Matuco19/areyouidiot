# NeutronScript Docs: Built-In Modules: cutils: cFloat

This module provides utilities for working with floating-point numbers for C-style programming.

## cFloat

```nnsp
cutils.cFloat(value)
```

This will cast the given value to a C-style floating-point type.

## Example

```nnsp
import:cutils
floatValue = cutils.cFloat(3.14)
```

This will create a new C-style floating-point value with the value of 3.14.
This is useful for converting values to a specific type that is compatible with C-style data structures, allowing for interoperability with C libraries and functions that expect data in a specific format.

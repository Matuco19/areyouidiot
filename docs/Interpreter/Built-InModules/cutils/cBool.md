# NeutronScript Docs: Built-In Modules: cutils: cBool

This module provides utilities for working with boolean values for C-style programming.

## cBool

```nnsp
cutils.cBool(value)
```

This will cast the given value to a C-style boolean type.

## Example

```nnsp
import:cutils
isTrue = cutils.cBool(true)
isFalse = cutils.cBool(false)

```

This will create two C-style boolean values, one representing true and the other false.

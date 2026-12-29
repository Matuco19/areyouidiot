# AYI Docs: Built-In Modules: cutils: stringAt

[NON-EXISTENT]

This function provides utilities for working with strings in a C-style format.

## stringAt

```ayi
cutils.stringAt(buffer, index)
```

This will return the character at the specified index in the C-style string buffer.

## Example

```ayi
import:cutils
buffer = cutils.stringAt("Hello, world!", 7)
```

This will return an integer representing the firsts 7 bytes of the string "Hello, world!" as a C-style character.
This is useful for accessing individual characters in a string in a way that is compatible with C-style string manipulation functions.

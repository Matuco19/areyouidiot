# AYI Docs: Built-In Modules: regex: find

[NON-EXISTENT]

This module allows you to find a string in a string.

## find

```ayi
regex.find("pattern", "string")
```

This will find the string in the string.

## Example

```ayi
import:regex

result_find = regex.find("(\\d+)", "abc123def")
print(result_find) !# Return "123"
```

This will find the string "123" in the string "abc123def".

## Return Value

When the script finishes running, the return value will be in the console:

```bash
123
```

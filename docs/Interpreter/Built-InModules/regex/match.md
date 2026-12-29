# AYI Docs: Built-In Modules: regex: match

[NON-EXISTENT]

This module allows you to match a string with a regex pattern.

## match

```ayi
regex.match("pattern", "string")
```

This will match the string with the regex pattern.

## Example

```ayi
import:regex

result = regex.match("^[a-z]+$", "hello")
print(result) !# Return True
```

This will match the string "hello" with the regex pattern "^[a-z]+$".

## Return Value

When the script finishes running, the return value will be in the console:

```bash
true
```

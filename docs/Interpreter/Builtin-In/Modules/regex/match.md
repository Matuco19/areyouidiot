# AYI Docs: Built-In Modules: regex: match

Checks whether a regex pattern matches at the start of a string. Use `fullMatch` to require a match across the entire string.

## match

```ayi
match(pattern: str, text: str)
```

## Example

```ayi
import:regex

result = regex.match("^[a-z]+$", "hello")
print(result) !# Return True
```

This will return `true` because the pattern matches the string from its beginning.

## Return Value

Returns a boolean value:

```bash
true
```

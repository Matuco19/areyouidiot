# AYI Docs: Built-In Modules: regex: split

Splits a string at each non-overlapping match of a regex pattern.

## split

```ayi
split(pattern: str, text: str)
```

## Example

```ayi
import:regex

result_split = regex.split("\\s+", "split this text")
print(result_split) !# Return ["split", "this", "text"]
```

This will split the string at each whitespace sequence.

## Return Value

Returns an array of the parts between matches:

```bash
["split", "this", "text"]
```

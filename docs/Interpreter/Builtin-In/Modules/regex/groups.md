# AYI Docs: Built-In Modules: regex: groups

Returns the full match and its capture groups from the first match of a regex pattern.

## groups

```ayi
groups(pattern: str, text: str)
```

## Example

```ayi
import:regex

result_groups = regex.groups("(\\d+)", "abc123def")
print(result_groups) !# Return ["123", "123"]
```

This will return the full match and capture group, both containing `"123"`.

## Return Value

Returns an array containing the full match followed by each capture group, or `null` if there is no match:

```bash
["123", "123"]
```

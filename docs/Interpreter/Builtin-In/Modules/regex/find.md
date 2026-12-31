# AYI Docs: Built-In Modules: regex: find

Searches a string for the first match of a regex pattern and returns the selected match or capture group. The optional group index defaults to `0`, the full match.

## find

```ayi
find(pattern: str, text: str, group: int = 0)
```

## Example

```ayi
import:regex

result_find = regex.find("(\\d+)", "abc123def")
print(result_find) !# Return "123"
```

This will return the first match, `"123"`.

## Return Value

Returns the selected match as a string, or `null` if the pattern does not match:

```bash
123
```

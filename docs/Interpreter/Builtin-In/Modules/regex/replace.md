# AYI Docs: Built-In Modules: regex: replace

Replaces every non-overlapping match of a regex pattern with replacement text. Use `$1` or `${1}` to insert a capture group, and `$$` to insert a dollar sign.

## replace

```ayi
replace(pattern: str, text: str, replacement: str)
```

## Example

```ayi
import:regex

result_replace = regex.replace("(\\d+)", "abc123def", "X")
print(result_replace) !# Return "abcXdef"
```

This will replace the matched digits with `"X"`.

## Return Value

Returns the updated string:

```bash
abcXdef
```

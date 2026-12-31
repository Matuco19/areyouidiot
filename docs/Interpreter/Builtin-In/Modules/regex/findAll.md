# AYI Docs: Built-In Modules: regex: findAll

Returns all non-overlapping matches of a regex pattern in a string.

## findAll

```ayi
findAll(pattern: str, text: str)
```

## Example

```ayi
import:regex

result = regex.findAll("\\d+", "a12 b345")
print(result) !# Return ["12", "345"]
```

The matches are returned in the order they appear in the input.

## Return Value

This function returns a list of matching strings. If there are no matches, it returns an empty list.

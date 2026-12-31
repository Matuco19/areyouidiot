# AYI Docs: Built-In Modules: regex: fullMatch

Checks whether a regex pattern matches the entire string.

## fullMatch

```ayi
fullMatch(pattern: str, text: str)
```

## Example

```ayi
import:regex

print(regex.fullMatch("[a-z]+", "hello")) !# Return True
```

This will return whether the entire string matches the regex pattern.

## Return Value

This function returns `true` if the entire string matches the pattern, or `false` otherwise.

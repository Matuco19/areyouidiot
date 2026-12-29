# AYI Docs: Built-In Modules: regex: groups

[NON-EXISTENT]

This module allows you to get the groups of a regex match.

## groups

```ayi
regex.groups("pattern", "string")
```

This will get the groups of the regex match.

## Example

```ayi
import:regex

result_groups = regex.groups("(\\d+)", "abc123def")
print(result_groups) !# Return ["123", "123"]
```

This will get the groups of the regex match "123" in the string "abc123def".

## Return Value

When the script finishes running, the return value will be in the console:

```bash
["123", "123"]
```

# AYI Docs: Built-In Modules: regex: split

[NON-EXISTENT]

This module allows you to split a string with a regex pattern.

## split

```ayi
regex.split("pattern", "string")
```

This will split the string with the regex pattern.

## Example

```ayi
import:regex

result_split = regex.split("\\s+", "split this text")
print(result_split) !# Return ["split", "this", "text"]
```

This will split the string "split this text" with the regex pattern "\s+".

## Return Value

When the script finishes running, the return value will be in the console:

```bash
["split", "this", "text"]
```

# NeutronScript Docs: Built-In Modules: regex: replace

This module allows you to replace a string with a regex pattern.

## replace

```nnsp
regex.replace("pattern", "string", "replacement", flags)
```

This will replace the string with the regex pattern.

## Example

```nnsp
import:regex

result_replace = regex.replace("(\\d+)", "abc123def", "X")
print(result_replace) !# Return "abcXXXdef"
```

This will replace the string "123" with the string "X" in the string "abc123def".

## Return Value

When the script finishes running, the return value will be in the console:

```bash
abcXXXdef
```

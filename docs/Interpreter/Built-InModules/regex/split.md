# NeutronScript Docs: Built-In Modules: regex: split

This module allows you to split a string with a regex pattern.

## split

```nnsp
regex.split("pattern", "string")
```

This will split the string with the regex pattern.

## Example

```nnsp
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

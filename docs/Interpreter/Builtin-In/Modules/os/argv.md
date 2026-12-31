# AYI Docs: Built-In Modules: os: argsv

this list allows you to get the command line arguments passed to the script.

## argsv

```ayi
argsv
```

## Example

```ayi
import:os

for[arg in os.argv][
    print(arg)
]
```

Usage:

```bash
areyouidiot file.ayi arg1 arg2 arg3
```

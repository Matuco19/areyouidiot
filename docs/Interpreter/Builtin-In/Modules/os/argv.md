# AYI Docs: Built-In Modules: os: argv

This list contains the command-line arguments passed to the script.

## argv

```ayi
argv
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

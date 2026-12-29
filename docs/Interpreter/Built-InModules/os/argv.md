# NeutronScript Docs: Built-In Modules: os: argsv

this list allows you to get the command line arguments passed to the script.

## argsv

```nnsp
argsv
```

## Example

```nnsp
import:os

for[arg in os.argv][
    print(arg)
]
```

Usage:

```nnsp
neutronscript file.nnsp arg1 arg2 arg3
```

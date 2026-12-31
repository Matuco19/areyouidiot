# AYI Docs: Built-In Modules: os: isDebuggerPresent

Checks whether a debugger is attached to the running process.

## isDebuggerPresent

```ayi
isDebuggerPresent()
```

## Example

```ayi
import:os

if[os.isDebuggerPresent()][ !# return a bool
    print("A debugger is attached to this process.")
], else[
    print("No debugger is attached to this process.")
]
```

This will print whether a debugger is attached to the current process.

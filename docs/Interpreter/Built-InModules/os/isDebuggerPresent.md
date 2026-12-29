# NeutronScript Docs: Built-In Modules: os: isDebuggerPresent

This function allows you to check if a debugger is currently attached to the running process.

## isDebuggerPresent

```nnsp
isDebuggerPresent()
```

## Example

```nnsp
import:os

if[os.isDebuggerPresent()][
    print("A debugger is attached to this process.")
], else[
    print("No debugger is attached to this process.")
]
```

This will print whether a debugger is attached to the current process.

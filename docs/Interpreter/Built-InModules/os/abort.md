# NeutronScript Docs: Built-In Modules: os: abort

This function allows you to abort the current running process.

## abort

```nnsp
abort()
```

## Example

```nnsp
import:os

print("Process abort after printing this line")

!# Abort the current running process
os.abort()

print("Process abort before printing this line")
```

This will abort the current running process after printing the first line and before printing the second line.

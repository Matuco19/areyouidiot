# AYI Docs: Built-In Modules: os: exit

This function exits the current process with an optional exit code. The default code is `0`.

## exit

```ayi
exit(code: int = 0)
```

## Example

```ayi
import:os

print("Process abort after printing this line")

!# Abort the current running process
os.exit()

print("Process abort before printing this line")
```

This will abort the current running process after printing the first line and before printing the second line.

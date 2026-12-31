# AYI Docs: Built-In Modules: os: exit

This function allows you to abort the current running process.

## exit

```ayi
exit()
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

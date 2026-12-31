# AYI Docs: Built-In Modules: os: cpuCount

Returns the number of CPUs available to the process, or `1` if it cannot be determined.

## cpuCount

```ayi
cpuCount()
```

## Example

```ayi
import:os

print(os.cpuCount())
```

This will print the number of CPUs available to the process (at least 1).

# NeutronScript Docs: Built-In Modules: time: asctime

This function convert a time value into a human-readable string format.

## asctime

```nnsp
asctime(t)
```

## Example

```nnsp
import:time

t = time.gmtime(0)
print(time.asctime(t))
```

This will print the formatted string for the epoch.

## Return Value

This function returns a string.

```bash
Thu Jan  1 00:00:00 1970
```

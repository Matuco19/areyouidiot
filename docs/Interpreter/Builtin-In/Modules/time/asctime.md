# AYI Docs: Built-In Modules: time: asctime

Formats a time dictionary as a human-readable string. If no value is provided, the current local time is used.

## asctime

```ayi
asctime([time])
```

## Example

```ayi
import:time

t = time.gmtime(0)
print(time.asctime(t))
```

This will format the UTC time dictionary for the Unix epoch.

## Return Value

This function returns a string.

```bash
Thu Jan  1 00:00:00 1970
```

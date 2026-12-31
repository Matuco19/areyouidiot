# AYI Docs: Built-In Modules: time: strftime

Formats a time dictionary using the specified format string. If no time dictionary is provided, the current local time is used.

## strftime

```ayi
strftime(format: str, [time])
```

## Example

```ayi
import:time

print(time.strftime("%m/%d/%Y, %H:%M:%S", time.gmtime(0)))
```

This will print the UTC time for the Unix epoch in the requested format.

## Return Value

This function returns the formatted string:

```bash
01/01/1970, 00:00:00
```

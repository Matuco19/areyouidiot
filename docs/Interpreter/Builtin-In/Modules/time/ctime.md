# AYI Docs: Built-In Modules: time: ctime

Formats a Unix timestamp as a local time string. If no timestamp is provided, the current time is used.

## ctime

```ayi
ctime([seconds])
```

## Example

```ayi
import:time

print(time.ctime(1672215379))
```

This will print the local time for the specified timestamp.

## Return Value

Returns a formatted string for the timestamp in the local time zone.

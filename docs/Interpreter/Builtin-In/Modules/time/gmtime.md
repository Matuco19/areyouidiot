# AYI Docs: Built-In Modules: time: gmtime

Converts a Unix timestamp to a time dictionary in UTC. If no timestamp is provided, the current time is used.

## gmtime

```ayi
gmtime([seconds])
```

## Example

```ayi
import:time

print(time.gmtime(0))
```

This will print the `struct_time` dictionary for the epoch in UTC.

## Return Value

This function returns a dictionary with the fields `year`, `month`, `day`, `hour`, `minute`, `second`, `weekday`, `yearday`, `isdst`, `gmtoff`, and `zone`. For the Unix epoch, its values represent:

```bash
1970-01-01 00:00:00
```

Or you can specify:

```ayi
import:time

print("UTC Year:", time.gmtime().year)
print("UTC Month:", time.gmtime().month)
print("UTC Day:", time.gmtime().day)
print("UTC Hour:", time.gmtime().hour)
print("UTC Minute:", time.gmtime().minute)
print("UTC Second:", time.gmtime().second)
print("UTC Weekday:", time.gmtime().weekday)
print("UTC Yearday:", time.gmtime().yearday)
print("UTC Is Daylight Saving Time:", time.gmtime().isdst)
```

`weekday` is numbered Monday `0` through Sunday `6`; `yearday` is numbered from `1`. `gmtoff` is the UTC offset in seconds, and `zone` is a time-zone name or `null`.

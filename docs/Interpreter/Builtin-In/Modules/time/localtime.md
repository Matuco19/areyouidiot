# AYI Docs: Built-In Modules: time: localtime

Converts a Unix timestamp to a time dictionary in the local time zone. If no timestamp is provided, the current time is used.

## localtime

```ayi
localtime([seconds])
```

## Example

```ayi
import:time

print(time.localtime(0))
```

This will print the local time dictionary for the specified timestamp.

## Return Value

This function returns a dictionary with the fields `year`, `month`, `day`, `hour`, `minute`, `second`, `weekday`, `yearday`, `isdst`, `gmtoff`, and `zone`. Field values reflect the local time zone and may differ by system.

Or you can specify:

```ayi
import:time

print("Local year:", time.localtime().year)
print("Local month:", time.localtime().month)
print("Local day:", time.localtime().day)
print("Local hour:", time.localtime().hour)
print("Local minute:", time.localtime().minute)
print("Local second:", time.localtime().second)
print("Local weekday:", time.localtime().weekday)
print("Local yearday:", time.localtime().yearday)
print("Local daylight saving time:", time.localtime().isdst)
```

`weekday` is numbered Monday `0` through Sunday `6`; `yearday` is numbered from `1`. `gmtoff` is the UTC offset in seconds, and `zone` is a time-zone name or `null`.

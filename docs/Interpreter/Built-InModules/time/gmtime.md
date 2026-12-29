# NeutronScript Docs: Built-In Modules: time: gmtime

This function converts a time expressed in seconds since the epoch to a `struct_time` in UTC. If `secs` is not provided or is `None`, the time returned by `time()` is used.

## gmtime

```nnsp
gmtime([secs])
```

## Example

```nnsp
import:time

print(time.gmtime(0))
```

This will print the `struct_time` for the epoch in UTC.

## Return Value

This function returns an object that if not specified, it returns a value like:

```bash
1970-01-01 00:00:00
```

Or you can specify:

```nnsp
import:time

print("UTC Year:", time.gmtime().year)
print("UTC Month:", time.gmtime().month)
print("UTC Day:", time.gmtime().mday)
print("UTC Hour:", time.gmtime().hour)
print("UTC Minute:", time.gmtime().minute)
print("UTC Second:", time.gmtime().second)
print("UTC Weekday:", time.gmtime().wday)
print("UTC Yearday:", time.gmtime().yday)
print("UTC Is Daylight Saving Time:", time.gmtime().isdst)
```

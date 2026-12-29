# AYI Docs: Built-In Modules: time: localtime

This function allows you to convert a time in seconds since the epoch to a struct_time object. If no argument is provided, the current time is used.

## localtime

```ayi
localtime(epoch_seconds)
```

## Example

```ayi
import:time

print(time.localtime(1672215379))
```

This will print the struct_time dictionary object.

## Return Value

This function returns an object that if not specified, it returns a value like:

```bash
2020-04-10 15:36:19
```

Or you can specify:

```ayi
import:time

print("UTC Year:", time.gmtime().year)
print("UTC Month:", time.gmtime().month)
print("UTC Monthday:", time.gmtime().monthday)
print("UTC Hour:", time.gmtime().hour)
print("UTC Minute:", time.gmtime().minute)
print("UTC Second:", time.gmtime().second)
print("UTC Weekday:", time.gmtime().weekday)
print("UTC Yearday:", time.gmtime().yearday)
print("UTC Is Daylight Saving Time:", time.gmtime().isdst)
```

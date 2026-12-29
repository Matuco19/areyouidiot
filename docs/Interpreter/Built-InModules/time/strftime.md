# AYI Docs: Built-In Modules: time: strftime

This function allows you to format a time in a readable format.

## strftime

```ayi
strftime(format, struct_time)
```

## Example

```ayi
import:time

print(time.strftime("%m/%d/%Y, %H:%M:%S", time.localtime(1672215379)))
```

This will print the current time in the readable format.

## Return Value

```bash
04/10/2020, 15:36:19
```

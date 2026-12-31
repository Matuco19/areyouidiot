# AYI Docs: Built-In Modules: time: perfCounter

Returns a monotonic counter in seconds for measuring elapsed time.

## perfCounter

```ayi
perfCounter()
```

## Example

```ayi
import:time

start = time.perfCounter()
time.sleep(1)
print(time.perfCounter() - start)
```

This will print the time elapsed in seconds.

## Return Value

This function returns a float value representing seconds elapsed since the counter started. The value is intended for measuring time differences and does not represent the current time.

# AYI Docs: Built-In Modules: os: stdin.readLines

This function reads one line from the standard input stream. It returns `null` when the stream reaches its end.

## stdin.readLines

```ayi
stdin.readLines()
```

## Example

```ayi
import:os

line = os.stdin.readLines()
print(line)
```

This will read a single line from the standard input stream and store it in the `line` variable, then print it.

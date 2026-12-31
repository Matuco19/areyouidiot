# AYI Docs: Built-In Modules: os: stdout.terminalSize

Returns the terminal size as `[width, height]`. If the size cannot be read from the terminal, the function uses the `COLUMNS` and `LINES` environment variables, falling back to `80` columns and `24` rows.

## stdout.terminalSize

```ayi
stdout.terminalSize()
```

## Example

```ayi
import:os

sz = os.stdout.terminalSize()
!# prints something like: [120, 30]
os.stdout.write("Terminal size: ${sz}\n")
```

Returns a list containing two integers: width in columns, then height in rows.

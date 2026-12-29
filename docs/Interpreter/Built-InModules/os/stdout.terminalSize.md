# AYI Docs: Built-In Modules: os: stdout.terminalSize

Returns the current terminal size as a list [width, height]. This function works cross-platform (Windows, Linux, macOS). Falls back to environment variables `COLUMNS`/`LINES` or a sensible default (80x24) when size cannot be determined.
This function is useful for terminal applications that need to adapt their layout based on the terminal size, such as text editors, command-line interfaces, or any TUI (Text User Interface) applications.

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

Returns a list containing two integers: width (columns) then height (rows).

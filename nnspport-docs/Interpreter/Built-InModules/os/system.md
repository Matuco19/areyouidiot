# AYI Docs: Built-In Modules: os: system

[NON-EXISTENT]

This function allows you to run a shell command and returns the command's exit status as an integer. It behaves similarly to Python's `os.system()` function: the command is executed inside a platform shell (`cmd /C` on Windows and `sh -c` on Unix-like platforms).

## system

```ayi
system(command: str)
```

## Example: Run a simple command

```ayi
import:os

os.system("echo Hello from system")
```

This will run the `echo` command using the system shell and will print `Hello from system` to stdout.

## Example: Get the exit code

```ayi
import:os

exit_code = os.system("exit 42")
print(exit_code)
```

This will print `42` because the command intentionally returned that exit status.

## Parameters

| Parameter | Description |
|-----------|-------------|
| `command` | A string containing the shell command to execute. |

## Return Value

Returns the exit code as a `Number (Integer)` value. If the platform-specific `ExitStatus` does not contain an exit code (for example, the process was terminated by a signal on Unix), the function returns `-1`.

## Notes

- `system()` runs the command through a shell; be careful when executing untrusted input as it may lead to command injection vulnerabilities.
- Use `subprocess.exec()` when you need the command's stdout, stderr, or a richer result object — `system()` only returns the exit code.
- If the command cannot be executed, `system()` will raise an error (a runtime error string).

# AYI Docs: Built-In Modules: subprocess: exec

[NON-EXISTENT]

This function allows you to execute a command in the terminal.

## exec

```ayi
exec("command", {env_vars})
```

## Example

```ayi
import:subprocess

subprocess.exec("echo Hello, World!")
```

This will execute the command `echo Hello, World!` in the terminal.

## Parameters

| Parameter | Description |
|-----------|-------------|
| `command` | The command to execute |
| `env_vars` | (Optional) A dictionary of environment variables to set for the command |

## Return Value

The output of the exec function is a dictionary data type with the following keys:

| Key | Description |
|-----------|-------------|
| `stdout` | The standard output of the command |
| `stderr` | The standard error of the command |
| `exitcode` | The exit code of the command |

## Example 2: Basic Usage

```ayi
import:subprocess

print(subprocess.exec("echo Hello, World!"))
```

This will print a dictionary similar to this (output may vary slightly):

```json
{
    "stdout": "Hello, World!\\n",
    "stderr": "",
    "exitcode": 0
}
```

## Example 3: Using Environment Variables

You can pass a dictionary of environment variables to the `exec` function.

```ayi
import:subprocess

!# Note: The command syntax for accessing environment variables
!# differs between operating systems.

!# command = "echo $MY_CUSTOM_VAR" !# For Linux/macOS
command = "echo %MY_CUSTOM_VAR%" !# For Windows

env_vars = {
    "MY_CUSTOM_VAR": "Hello from env!"
}

result_with_env = sp.exec(command, env_vars)
print(result_with_env["stdout"])
```

This will print:

```bash
Hello from env!
```

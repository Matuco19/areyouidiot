# NeutronScript Docs: Built-In Modules: subprocess: kill

This function allows you to kill a process.

## kill

```nnsp
kill(pid)
```

## Example

```nnsp
import:subprocess

subprocess.kill(1234)
```

This will kill the process with the PID 1234.

## Parameters

| Parameter | Description |
|-----------|-------------|
| `pid` | The PID of the process to kill |

## Return Value

This function returns a dictionary data type with the following keys:

| Key | Description |
|-----------|-------------|
| `stdout` | The standard output of the command |
| `stderr` | The standard error of the command |
| `returncode` | The return code of the command |

## Example 2

```nnsp
import:subprocess

print(subprocess.kill(1234))
```

This will print:

```bash
{
    "stdout": "",
    "stderr": "",
    "returncode": 0
}
```

# NeutronScript Docs: Built-In Modules: os: stdout.writelines

This function allows you to write multiple strings to the standard output (stdout).

## Example

```nnsp
import:os

os.stdout.writelines(["This is a test\\n", "of the writelines method.\\n"])
os.stdout.flush()
```

This will print multiple lines to the console.

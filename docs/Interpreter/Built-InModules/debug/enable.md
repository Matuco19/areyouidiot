# NeutronScript Docs: Built-In Modules: debug: enable

This module allows you to enable debug mode.

## enable

```nnsp
debug.enable()
```

This will enable debug mode.

## Example

```nnsp
import:debug

debug.enable()

print("Hello, World!")
```

When debug mode is enabled, you can see the debug logs in the console when your script finishes running.

## Return Value

When the script finishes running, the return value will be in the console:

```nnsp
Debug mode enabled.
Hello, World!
Debug: Execution time: 411.1µs
Debug: Final environment (23 variables)
```

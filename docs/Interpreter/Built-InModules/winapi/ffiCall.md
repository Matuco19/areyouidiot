# NeutronScript Docs: Built-In Modules: winapi: ffiCall

This function allows you to call a function from a DLL.

## ffiCall

```nnsp
ffiCall("some.dll", "SomeFunction", [param1, param2, ...], "i32")
```

| Parameter | Description |
|-----------|-------------|
| `some.dll` | The path to the DLL file |
| `SomeFunction` | The name of the function to call |
| `[param1, param2, ...]` | The parameters to pass to the function |
| `"i32"` | The return type of the function |

## Example

```nnsp
import:winapi

winapi.ffiCall("user32.dll", "MessageBoxW", [1, 0, 0, 0], "i32")
```

This will call the `MessageBoxW` function from the `user32.dll` DLL with the parameters `1`, `0`, `0`, and `0` and return an `i32` value.

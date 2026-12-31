# AYI Docs: Built-In Modules: os: getenv

Returns the value of an environment variable.

## getenv

```ayi
getenv(name: str, default: any = null)
```

## Example

```ayi
import:os

print(os.getenv("HOME"))
```

This will print the value of `HOME`, or `null` if it is not set. You can pass a second argument to use a different default value.

# AYI Docs: Built-In Modules: os: getenv

This function allows you to get the value of an environment variable.

## getenv

```ayi
getenv(name: str, default: any = null)
```

## Example

```ayi
import:os

print(os.getenv("HOME"))
```

This will print the value of the environment variable, or null if it is not set.

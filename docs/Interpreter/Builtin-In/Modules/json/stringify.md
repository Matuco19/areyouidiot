# AYI Docs: Built-In Modules: json: stringify

Converts a value to a JSON string. An optional second argument controls indentation: `true` uses two spaces, a positive integer sets the indentation width (up to 16), and `false` or `null` produces compact JSON.

## stringify

```ayi
stringify(value, [indent])
```

## Example

```ayi
import:json

print(json.stringify({"name": "John", "age": 30}))
```

This will print the JSON string.

## Return Value

```bash
{"name": "John", "age": 30}
```

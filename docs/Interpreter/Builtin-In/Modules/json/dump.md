# AYI Docs: Built-In Modules: json: dump

Writes a value as JSON to a file. An optional third argument controls indentation: `true` uses two spaces, a positive integer sets the indentation width (up to 16), and `false` or `null` produces compact JSON.

## dump

```ayi
dump(value, file_path, [indent])
```

## Example

```ayi
import:json

json.dump({"name": "John", "age": 30}, "data.json")
```

This will write the JSON representation of the value to `data.json`.

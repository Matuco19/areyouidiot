# AYI Docs: Built-In Modules: json: parse

Parses a JSON string and returns the value it represents.

## parse

```ayi
parse(json_string: str)
```

## Example

```ayi
import:json

print(json.parse("{\"name\": \"John\", \"age\": 30}"))
```

This will print the parsed value.

## Return Value

```bash
{"name": "John", "age": 30}
```

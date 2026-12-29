# NeutronScript Docs: Built-In Modules: json: parse

This function allows you to parse a JSON string and return a dictionary.

## parse

```nnsp
parse(json_string)
```

## Example

```nnsp
import:json

print(json.parse("{\"name\": \"John\", \"age\": 30}"))
```

This will print the dictionary.

## Return Value

```bash
{"name": "John", "age": 30}
```

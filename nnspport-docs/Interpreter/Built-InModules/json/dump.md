# AYI Docs: Built-In Modules: json: dump

[NON-EXISTENT]

This function converts a value to JSON and optionally writes it to a file. If one argument is provided, returns the JSON string. If two arguments are provided, writes JSON to the file (second argument) and returns None.

## dump

```ayi
dump(dictionary, file_path)
```

## Example

```ayi
import:json

json.dump({"name": "John", "age": 30}, "data.json")
```

This will create a file called `data.json` and write the JSON string to it.

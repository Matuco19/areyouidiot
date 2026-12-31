# AYI Docs: Built-In Modules: json: load

Reads a JSON file and returns the value represented by its contents.

## load

```ayi
load(file_path: str)
```

## Example

```ayi
import:json

data = json.load("data.json")
print(data)
```

This will read `data.json` and return the value represented by its JSON contents.

# Neutronscript Interpreter Built-in: Fetch

[NON-EXISTENT]

## Fetch Overview

The `fetch` function is used to fetch a value from a URL.

## fetch()

The `fetch` function is used to fetch a value from a URL, specifying the method, headers, and body.

```nnsp
var1 = fetch("https://api.example.com/data")
print(var1)
```

By default, the `fetch` function will use the `GET` method. This will return the value from the URL `https://api.example.com/data`.

```nnsp
var2 = fetch("https://api.example.com/data", "POST", {"Content-Type": "application/json"}, "{\"key\":\"value\"}")
print(var2)
```

This will return the value from the URL `https://api.example.com/data` using the `POST` method with the body `{"key":"value"}`.

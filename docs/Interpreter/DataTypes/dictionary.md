# NeutronScript Data Type: Dictionary

Dictionary is a sequence of key-value pairs and can be defined using the `dict` keyword.

```nnsp
var1:dict = {"key1": "value1", "key2": "value2"}
```

Dictionary data type can be acessed using the `[]` operator.

```nnsp
print(var1["key1"]) !# will return "value1"
```

Dictionary can be add to another dictionary.

```nnsp
var1:dict = {"key1": "value1", "key2": "value2"}

var2:dict = {"key3": "value3", "key4": "value4"}

var3:dict = var1 + var2

print(var3) !# will return {"key1": "value1", "key2": "value2", "key3": "value3", "key4": "value4"}
```

Another simple example:

```nnsp
thisdict = {
  "brand": "Ford",
  "model": "Mustang",
  "year": 1964,
  "is_produced": false,
  "is_obsolete": true
}
print(thisdict["brand"]) !# will return Ford

print(thisdict) !# will return {"model": Str("Mustang"), "year": Int(1964), "brand": Str("Ford")}

if[thisdict["is_produced"]][
    print("Is produced!")
]

if[thisdict["is_obsolete"]][
    print("Is obsolete today!")
]
```

## dict()

dict() is a function that converts a value to a dictionary.

```nnsp
var1:dict = dict(`{"key1": "value1", "key2": "value2"}`)
```

This will return the dictionary `{"key1": "value1", "key2": "value2"}`.

## Dictionary Methods

### clear()

The `clear()` method removes all key-value pairs from the dictionary.

```nnsp
var1:dict = {"key1": "value1", "key2": "value2"}
var1.clear()
print(var1) !# will return {}
```

### get()

The `get()` method returns the value for a given key if it exists, or a default value if it doesn't.

```nnsp
var1:dict = {"key1": "value1", "key2": "value2"}
print(var1.get("key1")) !# will return "value1"
print(var1.get("key3", "default")) !# will return "default"
```

### keys()

The `keys()` method returns a list of the dictionary's keys.

```nnsp
var1:dict = {"key1": "value1", "key2": "value2"}
print(var1.keys()) !# will return ["key1", "key2"]
```

### values()

The `values()` method returns a list of the dictionary's values.

```nnsp
var1:dict = {"key1": "value1", "key2": "value2"}
print(var1.values()) !# will return ["value1", "value2"]
```

### items()

The `items()` method returns a list of the dictionary's key-value pairs. Each pair is represented as a two-element list `[key, value]`. This is particularly useful for iterating over a dictionary in a `for` loop with multi-variable assignment.

```nnsp
var1:dict = {"key1": "value1", "key2": "value2"}
print(var1.items()) !# will return [["key1", "value1"], ["key2", "value2"]]

for[k, v in var1.items()][
    print("key: ${k}, value: ${v}")
]
```

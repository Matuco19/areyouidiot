# Neutronscript Interpreter Built-in: Dir

[NON-EXISTENT]

## Dir Overview

The `dir` function returns a list of attributes and methods of an object.

## dir()

```nnsp
var1 = {"key1": "value1", "key2": "value2"}
print(dir(var1))
```

This will return a list of keys in the dictionary `{"key1": "value1", "key2": "value2"}` which are `["key1", "key2"]`. But you can use it with other types of values.

```nnsp
class:Person()[
    name = "John Doe"
    age = 30
    occupation = "Software Engineer"
]


print(dir(var2))
```

This will return a list of attributes of the `Person` class instance, which are `["name", "age", "occupation"]`.
You can also use it with imported modules to se their attributes and objects:

```nnsp
import:os
print(dir(os))
```

This will return a list of attributes and methods of the `os` module, which includes functions like `["name", "arch", ...]`, etc.

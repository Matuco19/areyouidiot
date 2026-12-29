# Neutronscript Interpreter Decorators

## Table of Contents

- [Neutronscript Interpreter Decorators](#neutronscript-interpreter-decorators)
  - [Table of Contents](#table-of-contents)
  - [Decorators Overview](#decorators-overview)
  - [@decorator](#decorator)
    - [Decorators with Parameters](#decorators-with-parameters)

## Decorators Overview

Decorators are a way to modify the behavior of functions or classes.

## @decorator

@decorator is a way to apply a decorator to a function or class.

```nnsp
function:decorator1(f)[
    print("Decorating function")
    return f
]

@decorator1
function:test()[
    print("Hello, World!")
]

test()
```

This will return "Decorating function" and "Hello, World!", this can be userful to make a log system or a cache system or something more complex that need to be applied to a function.
Decorators can return only a function, a object or null.

```nnsp
function:decorator2(f)[
    return null
]

@decorator2
function:test2()[
    print("Hello, World!")
]
test2()
```

This will make an error because test2 is not defined, this is because the decorator returned null, so the function was not defined.
Decorators can also return information about the function, like the name, the params, if is async, etc.

```nnsp
function:decorator3(f)[
    print(f.name)
    print(f.params)
    print(f.async)
    return f
]

@decorator3
function:test3(text)[
    print(text)
]
test3("Hello, World!")
```

This will return in terminal:

```bash
Hello, World!
test3
["text"]
false
```

### Decorators with Parameters

Decorators can also accept parameters, allowing for more flexible behavior.

```nnsp
function:decorator4(func, param1, param2)[
    print("Decorator with parameters")
    print("Param1:", param1)
    print("Param2:", param2)
    return func
]

@decorator4("test", 42)
function:test4()[
    print("Hello from test4!")
]

test4()
```

This will output:

```bash
Decorator with parameters
Param1: test
Param2: 42
Hello from test4!
```

This shows how decorators can be used to pass additional information or configuration to the decorator function, enhancing its functionality.

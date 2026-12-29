# areyou(an)idiot(?) Interpreter Introspection

## Table of Contents

- [areyou(an)idiot(?) Interpreter Introspection](#areyouanidiot-interpreter-introspection)
  - [Table of Contents](#table-of-contents)
  - [Introspection Overview](#introspection-overview)
  - [type()](#type)
  - [methods()](#methods)
  - [attributes()](#attributes)
  - [range()](#range)
  - [isCallable()](#iscallable)

## Introspection Overview

Neutronscript Interpreter has a built-in introspection system that allows you to inspect the structure and properties of an object at runtime.

## type()

type() is a function that returns the type of a value.

```ayi
print(type(1))
```

This will return "int".

## methods()

methods() is a function that returns the methods of a value.

```ayi
class:Vector()[
    x:int = 0
    y:int = 0
    z:int = 0
    function:__init__(self, x:int, y:int, z:int)[ 
        self.x = x
        self.y = y
        self.z = z
    ]
]

print(methods(Vector(1,3,45)))
```

This will return `["__init__"]`.

## attributes()

attributes() is a function that returns the attributes of a value.

```ayi
print(attributes(Vector(1,3,45)))
```

This will return `["self", "__init__", "x", "y", "z"]` because the `Vector` class has the attributes `self`, `__init__`, `x`, `y`, and `z`.

## range()

range() is a function that returns a range of numbers in a list using a start, end and step.

```ayi
print(range(1, 10))
```

This will return `[1, 2, 3, 4, 5, 6, 7, 8, 9]`.

```ayi
print(range(1, 10, 2))
```

This will return `[1, 3, 5, 7, 9]` because the step is 2, so it will return every 2 numbers.

## isCallable()

The `isCallable()` built-in can be used to determine if a value is callable (function, class, bound method, or object with a `__call__` attribute).

```ayi
print(isCallable(print))      !# true
print(isCallable(1))          !# false
obj = {"__call__": print}
print(isCallable(obj))        !# true
class:Sample()[
  function:foo(self)[
    print("hello")
  ]
]
inst = Sample()
print(isCallable(inst.foo))   !# true
```

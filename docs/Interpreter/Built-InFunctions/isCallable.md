# Neutronscript Interpreter Built-in: isCallable

[NON-EXISTENT]

## isCallable Overview

The `isCallable()` function returns `true` when the given value can be called (invoked) as a function. This function is useful for runtime introspection to determine if a value can be invoked with parentheses.

### What `isCallable` returns

`isCallable(obj)` returns `true` for the following value types:

- `Function` and all builtin functions
- `Partial` (partially applied functions)
- `Class` (calling a class constructs a new instance)
- Bound methods (e.g. `instance.method`)
- `Object` and `Dict` values that contain an `__call__` attribute whose value is a callable (e.g. a `Func`)

It returns `false` for values such as integers, strings, lists, and objects/dicts that do not provide a callable `__call__` attribute.

### Usage

```nnsp
print(isCallable(print))      !# true
print(isCallable(1))          !# false
print(isCallable(len))        !# true
obj = {"__call__": print}
print(isCallable(obj))        !# true
obj2 = {"__call__": 123}
print(isCallable(obj2))       !# false

class:Sample()[
    function:foo(self)[
        print("hello")
    ]
]
inst = Sample()
print(isCallable(inst.foo))   !# true
```

### Notes

- Instances themselves are not callable unless they expose a `__call__` attribute in their object representation (e.g. `Object` or `Dict` with a `__call__` function).
- The `isCallable` function mirrors how the interpreter's `call_function` mechanism treats values as callable.
- If you require stricter semantics (for example, only values directly accepted by `call_function`), adjust behavior accordingly in the interpreter's `call_function` or in the `isCallable` builtin.

### Errors

Calling `isCallable()` with zero or more than one argument will result in an error: `isCallable: expected 1 argument`.



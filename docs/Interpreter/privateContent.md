# Neutronscript Interpreter Private Content [NON-EXISTENT]

In the Neutronscript Interpreter, private content is used to define internal functions and variables that are not accessible from outside the file or module. This is useful for encapsulating functionality and preventing external access to certain parts of the code.

## Defining Private Content

Private content can be defined using the `_` keyword followed by the function or variable name. For example:

```ayi
test1 = "test1" !# This isnt a private variable

_test2 = "test2" !# This is a private variable

_testFunction()[
    print("This is a private function")
]
```

In this example, `test1` is a public variable, while `_test2` is a private variable. The function `_testFunction` is also private and can only be called from within the same file or module.

## Accessing Private Content

Private content can be accessed from within the same file or module without any special syntax. For example:

```ayi
print(_test2)
_testFunction()
```

In this example, both `_test2` and `_testFunction` can be accessed and called without any issues, as they are within the same file or module.

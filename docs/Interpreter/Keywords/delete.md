# Neutronscript Interpreter Keywords Delete

## Table of Contents

- [Neutronscript Interpreter Keywords Delete](#neutronscript-interpreter-keywords-delete)
  - [Table of Contents](#table-of-contents)
  - [delete Overview](#delete-overview)
  - [Deleting Variables](#deleting-variables)
    - [Deleting Variables in a List](#deleting-variables-in-a-list)
    - [Deleting Variables in a Dictionary](#deleting-variables-in-a-dictionary)
    - [Deleting Multiple Variables](#deleting-multiple-variables)
  - [Deleting Functions](#deleting-functions)
  - [Deleting Classes](#deleting-classes)
  - [Deleting Imports](#deleting-imports)

## delete Overview

The `delete` keyword is used to delete variables, functions, classes, and other objects.

## Deleting Variables

```nnsp
x = 10
del[x]
```

This will delete the variable `x` and make it inaccessible in the current scope (after the deletion).

### Deleting Variables in a List

You can also delete values in a list by using the `del` keyword specifying the index of the value you want to delete.

```nnsp
list = [1, 2, 3, 4, 5]
del[list[0]]
print(list) !# prints [2, 3, 4, 5]
```

This will delete the first element of the list and make it inaccessible in the current scope.

### Deleting Variables in a Dictionary

Also, you can delete values in a dictionary by using the `del` keyword specifying the key of the value you want to delete.

```nnsp
dict = {"a": 1, "b": 2, "c": 3}
del[dict["a"]]
print(dict) !# prints {"b": 2, "c": 3}
```

This will delete the variable `a` in the dictionary and make it inaccessible in the current scope.

### Deleting Multiple Variables

Finally, you can delete multiple variables by using the `del` keyword specifying the variables you want to delete.

```nnsp
x, y, z = 1, 2, 3
del[x, y]
```

This will delete the variables `x` and `y` and make them inaccessible in the current scope.

## Deleting Functions

```nnsp
function:foo()[
    print("Hello, World!")
]

del[foo()]
```

This will delete the function `foo()` and make it inaccessible in the current scope (after the deletion).
Note that you can't delete a function by calling with arguments. Example:

```nnsp
del[foo(1)] !# makes error
```

## Deleting Classes

```nnsp
class:Test()[
    print("Hello, World!")
]

del[Test()]
```

This will delete the class `Test()` and make it inaccessible in the current scope (after the deletion).

## Deleting Imports

```nnsp
import:os
del[os]
os.name !# makes error
```

This will delete the module `os` and make all the contents of the module inaccessible in the current scope (after the deletion).
Note that this doesn't delete the module from the file system. Just make it inaccessible in the current scope.

```nnsp
import:custom_module
del[custom_module] !# This doesn't uninstall the module, just make it inaccessible in the current scope.
```

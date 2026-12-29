# Neutronscript Interpreter Class

## Table of Contents

- [Neutronscript Interpreter Class](#neutronscript-interpreter-class)
  - [Table of Contents](#table-of-contents)
  - [Class Overview](#class-overview)
  - [Class Definition](#class-definition)
  - [Class Inheritance](#class-inheritance)
  - [Class Methods](#class-methods)
  - [Class Variables](#class-variables)
  - [Class Constructor](#class-constructor)

## Class Overview

Classes are used to create objects in Neutronscript.

## Class Definition

Classes are defined using the `class` keyword.

```nnsp
class:ClassName()[
    !# class body
]
```

## Class Inheritance

Classes can inherit from other classes by adding the parent class name after the class name, separated by a colon.

```nnsp
class:ClassName(ParentClass)[
    !# class body
]
```

## Class Methods

Methods are defined using the `function` keyword.

```nnsp
class:ClassName()[
    function:methodName(parameters)[
        !# method body
    ]
]

className = ClassName()
className.methodName(parameters)
```

## Class Variables

Variables are defined using the `=` operator and can be defined using .self.

```nnsp
class:ClassName()[
    self.variableName = value
]
```

## Class Constructor

The constructor is a method that is called when a class is instantiated.

```nnsp
class:ClassName()[
    function:__init__(parameters)[
        !# constructor body
    ]
]
```

Full example using all these features:

```nnsp
class:Animal()[
    function:__init__(self, name)[
        self.name = name
      ]

    function:make_sound(self)[
        print("Generic animal sound")
    ]
]

class:Dog(Animal)[
    function:make_sound(self)[
        print("Woof!")
    ]
]

class:Cat(Animal)[
    function:make_sound(self)[
        print("Meow!")
    ]
]

my_dog = Dog("Rex")
my_dog.make_sound() !# will return Woof!

my_cat = Cat("Whiskers")
my_cat.make_sound() !# will return Meow!
```

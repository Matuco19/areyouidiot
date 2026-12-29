# Neutronscript Interpreter Imports

## Table of Contents

- [Neutronscript Interpreter Imports](#neutronscript-interpreter-imports)
  - [Table of Contents](#table-of-contents)
  - [Imports Overview](#imports-overview)
  - [Importing a Module](#importing-a-module)
  - [Importing a Module From a File](#importing-a-module-from-a-file)
  - [Importing a Module From a File With a Specific Name](#importing-a-module-from-a-file-with-a-specific-name)
  - [Importing a Module From a File With a Specific Function](#importing-a-module-from-a-file-with-a-specific-function)
  - [Importing a Module Located in `ion_packages`](#importing-a-module-located-in-ion_packages)

## Imports Overview

Imports are used to import modules into the current file.

## Importing a Module

```nnsp
import:modulename
```

This will import the module "modulename" into the current file.

## Importing a Module From a File

```nnsp
import:./path/to/module/main/file.nnsp as mod

mod.function1()
```

This will import the module from the file "./path/to/module/main/file.nnsp" into the current file and rename it to "mod", because this type of import can't be used as file location name.

## Importing a Module From a File With a Specific Name

```nnsp
import:modulename as module1

module1.function1()
```

This will import the module "modulename" into the current file and rename it to "module1" by using the `as` keyword.

## Importing a Module From a File With a Specific Function

```nnsp
import:modulename[function1(), variable1, Class1()]
```

This will import only the function "function1()", the variable "variable1" and the class "Class1()" from the module "modulename".

## Importing a Module Located in `ion_packages`

All the modules downloaded from the Ion Package Manager are located in the `ion_packages` folder. You can import them by using only the module name.

```nnsp
import:modulename

modulename.function1()
```

This will import the module "modulename" into the current file.
This is same with global downloaded packages from the Ion Package Manager. See [Ion Package Manager Documentation](../Ion/basic.md) to learn more.

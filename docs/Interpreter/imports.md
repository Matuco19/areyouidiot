# areyou(an)idiot(?) Imports & Modules

An import loads a built-in module or a local `.ayi` module and binds it to a name in the current scope. AYI does not support importing selected functions, variables, or classes directly for now; access module exports through the module value.

## Table of Contents

- [areyou(an)idiot(?) Imports \& Modules](#areyouanidiot-imports--modules)
  - [Table of Contents](#table-of-contents)
  - [Import a built-in module](#import-a-built-in-module)
  - [Import a local module](#import-a-local-module)
  - [Choose an import name](#choose-an-import-name)
  - [Module files and exports](#module-files-and-exports)
  - [Caching and errors](#caching-and-errors)

## Import a built-in module

Use `import:name` to load a built-in module:

```ayi
import:math

print(math.sqrt(81))
```

The built-in modules are `math`, `os` and `time`. Built-ins are imported using a single module name. A name that is not a built-in is treated as an unknown module; use the `local.` prefix to import a file from your project.

## Import a local module

Local imports use `import:local.` followed by one or more dot-separated path components. The path is relative to the directory containing the importing file. AYI also checks the current working directory if it differs from that directory.

For example, this import:

```ayi
import:local.helpers
print(helpers.greet("Ada"))
```

loads the first existing candidate from the following list:

1. `helpers.ayi`
2. `helpers/main.ayi`
3. `helpers/__init__.ayi`

For a dotted path such as `import:local.tools.formatting`, AYI checks `tools/formatting.ayi`, then `tools/formatting/main.ayi`, and `tools/formatting/__init__.ayi` under each search directory.

`local` must be followed by a module path. `import:local` alone is an error. Relative path text such as `./module.ayi` is not part of the import syntax; use the dotted `local.` form.

## Choose an import name

By default, the imported value is bound to the final component of its import path. Use `as` to choose another local name:

```ayi
import:json as js
print(js.stringify({"ok": true}))

import:local.helpers as h
print(h.greet("Ada"))
```

The local alias example assumes the `helpers.ayi` module shown below. An alias changes the local binding name; it does not change the module's exports or file path.

## Module files and exports

Every top-level variable, function, and class defined by a local module is available as an attribute on the imported module:

```ayi
!# helpers.ayi
prefix = "Hello"

fn:greet(name) [str] [
    return "${prefix}, ${name}!"
]
```

```ayi
!# main.ayi, stored beside helpers.ayi
import:local.helpers
print(helpers.greet("Ada")) !# Hello, Ada!
```

Module exports are live: a function can update a module-level variable, and later reads through the module see the updated value. The importing file cannot assign to an imported module attribute directly. Call a module function to change module-owned state.

Each imported file runs in its own module scope. Its top-level definitions are available through the module value; they are not copied into the importing scope.

## Caching and errors

AYI caches each built-in and each canonical local file path. Importing the same module again during one interpreter run reuses its module value rather than executing the file again. The REPL keeps this cache for the session.

AYI creates a cache entry before executing a local module, which allows a circular import to see a partially initialized module. Avoid relying on exports that have not yet been defined when using circular imports.

A missing module, unreadable module file, syntax error in a module, or runtime error while loading it raises an error at the import site. These runtime errors can be caught with `try`/`catch`.

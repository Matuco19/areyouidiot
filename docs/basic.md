# NeutronScript Documentation: Basic Usage

NeutronScript is a dynamic, lightweight scripting language built in Rust. It offers a range of features including expression evaluation, control flow constructs, and support for user-defined functions and classes. This guide introduces the basic syntax and usage of NeutronScript.
To learn more in depth about the language, please refer to the documentation of the [interpreter](./Interpreter/).

## Language Features

### Comments

- Single-line comments start with `!#`.
- Multi-line comments are enclosed between `<#` and `#>`.

### Literals and Expressions

- **Numbers:** Write integers (e.g., `42`) and floats (e.g., `3.14`). You can use underscores (`_`) as a visual separator to improve readability for large numbers (e.g., `1_000_000`).
- **Booleans:** Use `true` or `false` directly.
- **Strings:** Enclosed in double quotes (e.g., "Hello") or template strings (e.g., \`Hello\`) and support interpolation using `${expression}` with all two types of strings.
- **Null Value:** Represented by `null`.

### Variables and Assignments

- Use the equal sign (`=`) for assignments. For example:

```nnsp
x = 10
message = "The value is ${x}"
```

#### Complex Assignments

NeutronScript also supports more complex assignment patterns, including chained and multiple assignments.

- **Chained Assignment:** You can assign values to nested data structures in a single line.

```nnsp
!# Assign to a nested list
matrix = [[1, 2], [3, 4]]
matrix[0][1] = 20   !# result: [[1, 20], [3, 4]]

!# Assign to a dictionary within a list
data = [{"id": 1}, {"id": 2}]
data[0]["id"] = 100 !# result: [{"id": 100}, {"id": 2}]
```

- **Multiple Assignment:** You can assign multiple values to multiple variables at once.

```nnsp
a, b = 10, 20

!# You can also assign to indexed targets
items = [0, 0, 0, 0]
items[0], items[1] = 7, 8 !# result: [7, 8, 0, 0]
```

### Operators

- **Arithmetic Operators:** `+`, `-`, `*`, `/`, `//`, `%`, `**` (with special handling for strings and numbers).
- **Comparison Operators:** `==`, `!=`, `<`, `>`, `<=`, `>=`.
- **Logical Operators:** `&&` (and), `||` (or), `!` (not).
- **Null Coalescing:** `??` returns the right-hand operand if the left-hand side is `null`.
- **Ternary Operator:** `if[condition][true_expr], else[false_expr]` for conditional expressions.

### Control Flow

#### If Statements

Use `if`, with optional `elif` and `else` branches. For example:

```nnsp
if[ x > 0 ][
    print("Positive")
], elif[ x == 0 ][
    print("Zero")
], else[
    print("Negative")
]
```

#### Loops

- **While Loop:**

```nnsp
while[ x < 10 ][
    print(x)
    x = x + 1
]
```

- **For Loop:** Iterate over lists:

```nnsp
for[item in list][
    print(item)
]
```

You can also iterate over key-value pairs in a dictionary using the `.items()` method and multi-variable assignment:

```nnsp
my_dict = {"a": 1, "b": 2}
for[key, value in my_dict.items()][
    print("key: ${key}, value: ${value}")
]

#### List Comprehensions

List comprehensions provide a concise way to create lists. They consist of a `for` loop, an expression to evaluate for each item, and an optional condition.

- **Basic List Comprehension:**

```nnsp
squares = [for[x in range(1, 6)][x * x]]
!# squares is now [1, 4, 9, 16, 25]
```

- **With a Conditional Filter:** You can filter items by adding an `if` condition.

```nnsp
evens = [for[x in range(1, 11)][if[x % 2 == 0][x]]]
!# evens is now [2, 4, 6, 8, 10]
```

- **With a Ternary Expression:** You can use a ternary `if/else` to transform items conditionally.

```nnsp
transformed = [for[x in range(1, 6)][if[x % 2 == 0][x * 10], else[x]]]
!# transformed is now [1, 20, 3, 40, 5]
```

### Functions

Define functions using `function:`. Functions support parameters (with optional default values) and may return a value using `return`.

```nnsp
function:add(a, b)[
    return a + b
]

result = add(5, 7)
print("Sum: " + result)
```

Anonymous functions (lambdas) are also supported using the same syntax without a name.

### Classes

Define classes with `class:`. Classes take parameters and have a body that can initialize fields or define methods.

```nnsp
class:Person(name, age)[
    print("Created person: " + name)
]
```

### Module Importing

Import modules or external NeutronScript files using `import:`. You can assign an alias:

```nnsp
import:os
import:mymodule.nnsp as mod
```

### Error Handling

Use a try-catch construct to handle errors gracefully:

```nnsp
try[
    !# Code that might throw an error
    riskyCode()
], catch[error][
    print("Error: " + error)
]
```

## Built-in Functions and Built-inModules

NeutronScript includes a rich set of built-in functions and modules:

- **print:** Outputs data to the console.
- **len, upper, abs, max, range:** String and mathematical functions.
- **Conversion:** `int`, `float`, `str`, `strPtr`, `list`, `dict` for type conversions.
- **File and Network:** `open`, `save`, `fetch` for file I/O and HTTP requests.
- **System and OS:** Modules like `os`, `time`, `subprocess`, `winapi`.
- **Additional Built-In Modules:** `json`, `websocket`, `regex`, `ffi`, `debug` and more are available for extended functionality.

## Example Script

Below is an example script demonstrating various language features:

```nnsp
!# This is a single-line comment

x = 5
print("x = " + x)

if[ x > 0 ][
    print("x is positive")
], elif[ x == 0 ][
    print("x is zero")
], else[
    print("x is negative")
]

function:add(a, b)[
    return a + b
]

result = add(10, 20)
print("Result: " + result)

for[item in [1, 2, 3, 4]][
    print("Item: " + item)
]

try[
    nonexistent = x / 0
], catch[err][
    print("Caught error: " + err)
]
```

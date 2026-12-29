# AYI Interpreter Built-in: Print

## Print Overview

The `print` function is used to print a message to the console.

## print()

```ayi
print("Hello, World!")
```

This will print the message `Hello, World!` to the console.
Print can handle multiple arguments:

```ayi
print("Hello", "World", 123)
```

[NON-EXISTENT]

This will print `Hello World 123` to the console, with each argument separated by a space.
Also, you can define a custom end character to replace the default newline character:

```ayi
print("Hello, World!", end=" ")
print("This is on the same line.")
```

This will print `Hello, World! This is on the same line.` on the same line.

You can also use the `flush` keyword argument to control the output buffering:

[NON-EXISTENT]

```ayi
import:time

print("This will be flushed immediately.", flush=true)
time.sleep(2)
print("This appears after a 2-second delay.")
```

When `flush` is set to `true`, the output is written to the console immediately instead of being buffered.

## err()

The `err` function is used to print an error message to the console.

```ayi
err("Error: Failed to open file")
```

This will print the error message `Error: Failed to open file` to the console.

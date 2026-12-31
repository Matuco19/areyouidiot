# AYI Docs: Built-In Modules: math: isclose

Checks whether two numbers are close within the specified relative or absolute tolerance.

## isclose

```ayi
isclose(a: number, b: number, rel_tol: number = 1e-9, abs_tol: number = 0)
```

## Example

```ayi
import:math

print(math.isclose(0.1 + 0.2, 0.3, 1e-9, 1e-9))
```

This will print whether the values are close to each other.

# Neutronscript Interpreter Built-in: Map

## Map Overview

The `map()` function is a built-in function in Neutronscript that takes a function and a list as arguments and applies the function to each item in the list, returning a new list with the results. This is useful for transforming data in a concise way.

### Usage

```nnsp
celsius = [0, 10, 20, 30, 40]
x = function(c)[ return (c * 9/5) + 32]
fahrenheit = map(x, celsius) !# will return [32.0, 50.0, 68.0, 86.0, 104.0]
print(fahrenheit)
```

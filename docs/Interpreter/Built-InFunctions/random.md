# AYI Interpreter Built-in: Random

## Random Overview

The `random` function is used to generate random numbers.

## random()

The `random` function is used to generate a random number, this number can be an integer or a float number. And can be generated in a range of numbers.

```ayi
print(random())
```

If no arguments are provided, the `random` function will generate a random integer number.

### Generating a random integer number

```ayi
print(random("int")) 
```

If no arguments are provided, the `random` function will generate a random integer number.

### Generating a random float number

```ayi
print(random("float")) 
```

If the `random` function is called with the `"float"` argument, it will generate a random float number.

### Generating a random integer number in a range

```ayi
print(random(1,10)) 
```

If the `random` function is called with two arguments, it will generate a random integer number between the two numbers.

### Generating a random float number in a range

```ayi
print(random(1.2,10, "float")) 
```

If the `random` function is called with two arguments and the `"float"` argument, it will generate a random float number between the two numbers.

### Generating a random int number with seed

```ayi
print(random("int", "seedhere")) 
```

A seed can be defined after random mode, the seed can also be `string`, `int`, `float` or even a `bool`!

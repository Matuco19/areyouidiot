# Neutronscript Statements: Logic Operators

## Table of Contents

- [Neutronscript Statements: Logic Operators](#neutronscript-statements-logic-operators)
  - [Table of Contents](#table-of-contents)
  - [Logic Operators Overview](#logic-operators-overview)
  - [==](#)
  - [!=](#-1)
  - [\>](#-2)
  - [\<](#-3)
  - [\>=](#-4)
  - [\<=](#-5)
  - [\&\&](#-6)
  - [||](#-7)
  - [??](#-8)
  - [! Operator](#-operator)

## Logic Operators Overview

Logic operators are used to evaluate conditions and return a boolean value.
Note that in the examples below, we will use the `if` statement to evaluate the condition, but you can use any statement that returns a boolean value.

## ==

The `==` operator is used to check if two values are equal.

```nnsp
if[1 == 1][
    print("1 is equal to 1")
]
```

This will return "1 is equal to 1".

## !=

The `!=` operator is used to check if two values are not equal.

```nnsp
if[1 != 2][
    print("1 is not equal to 2")
]
```

This will return "1 is not equal to 2".

## >

The `>` operator is used to check if a value is greater than another value.

```nnsp
if[1 > 2][
    print("1 is greater than 2")
]
```

This will return "1 is greater than 2".

## <

The `<` operator is used to check if a value is less than another value.

```nnsp
if[1 < 2][
    print("1 is less than 2")
]
```

This will return "1 is less than 2".

## >=

The `>=` operator is used to check if a value is greater than or equal to another value.

```nnsp
if[1 >= 1][
    print("1 is greater than or equal to 1")
]
```

This will return "1 is greater than or equal to 1".

## <=

The `<=` operator is used to check if a value is less than or equal to another value.

```nnsp
if[1 <= 2][
    print("1 is less than or equal to 2")
]
```

This will return "1 is less than or equal to 2".

## &&

The `&&` operator is used to check if two values are true.

```nnsp
if[1 == 1 && 2 == 2][
    print("1 is equal to 1 and 2 is equal to 2")
]
```

This will return "1 is equal to 1 and 2 is equal to 2".

## ||

The `||` operator is used to check if one of the values is true.

```nnsp
if[1 == 1 || 2 == 3][   
    print("1 is equal to 1 or 2 is equal to 3")
]
```

This will return "1 is equal to 1 or 2 is equal to 3".

## ??

The `??` operator is used to check if a value is null.

```nnsp
var1 = null ?? 1
```

This will return `1`.

## ! Operator

The `!` operator is used to negate a value.

```nnsp
if[!false][
    print("false is negated to true")
]
```

This will return "false is negated to true".

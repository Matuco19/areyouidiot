# Neutronscript Statements: unless

## Table of Contents

- [Neutronscript Statements: unless](#neutronscript-statements-unless)
  - [Table of Contents](#table-of-contents)
  - [unless Overview](#unless-overview)
  - [unless](#unless)

## unless Overview

unless is a statement that allows you to execute a block of code if a condition is false. See [logicOperators](./logicOperators.md) to learn all about supported operators for unless and other statements.

## unless

unless is a statement that allows you to execute a block of code if a condition is false.

```nnsp
a, b = 1, 2
unless[ a > b ][
  print("a is not greater than b")
], else[
  print("a is greater than b")
]
```

Unless also supports the `else` statement.

# Neutronscript Statements: Error Treatment

## Table of Contents

- [Neutronscript Statements: Error Treatment](#neutronscript-statements-error-treatment)
  - [Table of Contents](#table-of-contents)
  - [Error Treatment Overview](#error-treatment-overview)
  - [try/catch](#trycatch)

## Error Treatment Overview

Error Treatment is a statement that allows you to handle errors.

## try/catch

try/catch is a statement that allows you to handle errors.

```nnsp
try[
    riskyCode()
], catch[error][
    print("Error: " + error)
]
```

This will return "Error: " + the error message.

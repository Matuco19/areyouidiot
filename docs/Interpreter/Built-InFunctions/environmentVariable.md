# Neutronscript Interpreter Built-in: Environment Variable

[NON-EXISTENT]

## Environment Variable Overview

The environment variable functions are used to get and set environment variables.

## env

The `env` function returns the value of an environment variable. This can return the value of the system environment variables or the .env file variables.

```nnsp
secret = env.TMP
print(secret) 
```

This will return the value of the `TMP` system environment variable.

```env
TEST=secrets
```

```nnsp
secret2 = env.TEST
```

This will return the value of the `TEST` environment variable from the .env file.

## setenv

The env value can be changed or set using the `setenv` function.

```nnsp
setenv("TEST", "new_value", true)
```

This will set the `TEST` environment variable to `new_value` in the .env file. The third argument is optional and defaults to `true`. If it is set to `false`, the environment variable will be set in the system environment variables.

>[!CAUTION]
> This feature of setting environment variables in the system environment variables is instable for now. Is not recommended to use it.

# AYI Docs: Built-In Modules: threads: thread

[NON-EXISTENT]

This function allows you to create a new thread.

## thread

```ayi
thread(target)
```

## Example

```ayi
import:threads

thread1 = threads.thread(my_func())
```

This will create a new thread, but it will not start it. See [start](./start.md) and [join](./join.md) for more information.

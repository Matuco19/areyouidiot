# AYI Docs: Built-In Modules: threads: start

[NON-EXISTENT]

This function allows you to start a thread.

## start

```ayi
start()
```

## Example

```ayi
import:threads

thread1 = threads.thread(my_func())
thread1.start()
```

This will start the thread. See [join](./join.md) for more information on how to wait for the thread to finish.

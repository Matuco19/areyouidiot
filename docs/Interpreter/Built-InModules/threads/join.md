# AYI Docs: Built-In Modules: threads: join

[NON-EXISTENT]

This function allows you to wait for a thread to finish.

## join

```ayi
join()
```

## Example

```ayi
import:threads

thread1 = threads.thread(my_func())
thread1.start() !# thread is started
print("Waiting for thread to finish")
thread1.join() !# thread is joined
print("Main thread finished")
```

This will wait for the thread to finish and execute the code after the join.

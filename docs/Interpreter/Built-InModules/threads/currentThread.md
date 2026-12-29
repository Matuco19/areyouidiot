# NeutronScript Docs: Built-In Modules: threads: currentThread

This function allows you to get information about the current thread.

## currentThread

```nnsp
currentThread()
```

## Example

```nnsp
thread = threads.thread(function() [
    print(threads.currentThread())
])
```

This will print the current thread information by a dictionary. Example of result:

```json
{
    "id": 1,
    "name": "main"
}
```

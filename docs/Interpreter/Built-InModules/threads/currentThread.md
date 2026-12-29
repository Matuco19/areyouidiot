# AYI Docs: Built-In Modules: threads: currentThread

[NON-EXISTENT]

This function allows you to get information about the current thread.

## currentThread

```ayi
currentThread()
```

## Example

```ayi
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

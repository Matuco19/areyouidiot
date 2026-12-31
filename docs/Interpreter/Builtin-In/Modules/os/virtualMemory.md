# AYI Docs: Built-In Modules: os: virtualMemory

This function allows you to get information about virtual memory. The returned dictionary contains memory sizes in bytes and the memory usage percentage.

## virtualMemory

```ayi
virtualMemory()
```

## Example

```ayi
import:os

print(os.virtualMemory())
```

This will print a dictionary containing virtual memory information.

The dictionary contains the following values:

- `total`: total physical memory
- `free`: free physical memory
- `available`: memory available to programs
- `used`: total memory minus available memory
- `percent`: percentage of total memory that is used
- `buffers`: memory used by buffers, when available
- `cached`: cached memory, when available
- `swapTotal`: total swap memory
- `swapFree`: free swap memory
- `swapUsed`: total swap memory minus free swap memory

Some values may be zero when the operating system does not provide them. If memory information cannot be determined, the numeric values are zero.

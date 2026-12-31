# AYI Docs: Built-In Modules: os: virtualMemory

Returns virtual memory information. The dictionary contains memory sizes in bytes and memory usage as a percentage.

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

- `total`: total physical memory in bytes
- `free`: free physical memory in bytes
- `available`: memory available to programs in bytes
- `used`: total memory minus available memory in bytes
- `percent`: percentage of total memory that is used
- `buffers`: memory used by buffers in bytes, when available
- `cached`: cached memory in bytes, when available
- `swapTotal`: total swap memory in bytes
- `swapFree`: free swap memory in bytes
- `swapUsed`: total swap memory minus free swap memory in bytes

Some values may be zero when the operating system does not provide them. If memory information cannot be determined, the numeric values are zero.

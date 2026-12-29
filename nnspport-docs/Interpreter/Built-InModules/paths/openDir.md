# AYI Docs: Built-In Modules: paths: openDir

[NON-EXISTENT]

## OpenDir Overview

The `openDir` function is used to open a directory and return all the files and directories names in it.

## openDir

```ayi
var1 = paths.openDir("./test/")
```

This will open the directory `./test/` and return all the files and directories names in it.
Example of the output:

```bash
file.txt
dir1/
dir2/
file2.txt
```

If the directory does not exist, the function will return an os error.

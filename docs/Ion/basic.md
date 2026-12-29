# Ion Package Manager

## Basic

### Create a package

To create a package, you need to create a `setup.nnsp` file in the root of your package.

```nnsp
import:setup

setup.set("MyPackage", "Author Name", "Short description", "Long description", ["keyword1", "keyword2"], {"homepage": "https://example.com"}, "main.nnsp", "1.0.0")
```

### Installing a package

To install a package, you need to use the `ion link` command.

```bash
ion link <package-name>
```

Example:

```bash
ion link sample
```

This will install the package in the `ion_packages` directory. But you can install global packages too.

```bash
ion link <package-name> --global
```

Example:

```bash
ion link sample --global
```

#### Installing a specific version of a package

To install a specific version of a package, you need to use the `ion link` command with the `--version` flag.

```bash
ion link <package-name>@<version>
```

Example:

```bash
ion link sample@1.1.0
```

#### Installing a package from a local directory

To install a package from a local directory, you need to use the `ion link` command.

```bash
ion link <path-to-package>
```

Example:

```bash
ion link .
```

#### Updating a package

To update a package, you just need to run the install command again.

```bash
ion link <package-name>
```

Example:

```bash
ion link sample
```

### Uninstall a package

To uninstall a package, you need to use the `ion` command.

```bash
ion unlink <package-name>
```

Example:

```bash
ion unlink sample
```

### Listing installed packages

To list installed packages, you need to use the `ion list` command.

```bash
ion list
```

Or you can use the `ion list --global` command to list installed global packages.

```bash
ion list --global
```

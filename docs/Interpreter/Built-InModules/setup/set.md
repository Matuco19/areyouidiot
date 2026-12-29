# AYI Docs: Built-In Modules: setup: set

[NON-EXISTENT]

[DEPRECATE]

This module allows you to set the name, author, description, keywords, package URL, main script, and version of your package.

## set

```ayi
setup.set("MyPackage", "Author Name", "Short description", "Long description", ["keyword1", "keyword2"], {"homepage": "https://example.com"}, "main.nnsp", "1.0.0")
```

| Parameter | Description |
|-----------|-------------|
| `"MyPackage"` | The name of your package |
| `"Author Name"` | The name of the author |
| `"Short description"` | A short description of your package |
| `"Long description"` | A long description of your package |
| `["keyword1", "keyword2"]` | Keywords associated with your package |
| `{"homepage": "https://example.com"}` | The homepage URL of your package |
| `"main.nnsp"` | The main script of your package |
| `"1.0.0"` | The version of your package |

## Example

```ayi
import:setup

setup.set("MyPackage", "Author Name", "Short description", "Long description", ["keyword1", "keyword2"], {"homepage": "https://example.com"}, "main.nnsp", "1.0.0")
```

This will set the name, author, description, keywords, package URL, main script, and version of your package. This needs to be used in your `setup.nnsp` file. This is essential for your package to be recognized by the Ion Package Manager.

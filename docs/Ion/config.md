# Ion Package Manager - Config File

## Introduction

Ion Package Manager uses setup.toml file to identify and setup metadata of the package or project.
Example:

```toml
[metadata]
name="NeutronScript-Sample"
version="1.0.0"
main="src/main.nnsp"
shortDescription="Simple NNSP Package to show new setup.toml system!"
descriptionFile="docs/README.md"
authors=["Matuco19", "NSF"]
license="MATCO-1.0 Open-Source"
licenseFile="docs/LICENSE"

[dependencies]
sample="*"
sample2="0.1.3"
```

## [metadata]

This section includes all identifier metadata related of the project or package.

### name

This key will define your project/package name. This requires that the content contains only alphabetical characters, with numbers, underlines, but not blank spaces or unallowed characters, like `#`, `@`, `!`, `\` and others.

```toml
[metadata]
name="NeutronScript-Sample"
...
```

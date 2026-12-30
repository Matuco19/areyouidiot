# Conventions (internal)

This document explains design decisions, naming conventions, goals, formatting, and other internal codebase conventions, being important for contributors but insignificant for users of the language.

## Language Naming

areyou(an)idiot(?) officially uses the following names and nomenclature to refer to it:

- `areyouidiot`
- `ayi`
- `AYI`
- `areyou(an)idiot(?)`
- `AreYouIdiot`
- `areYouIdiot`

The first four nomenclatures are the most common everyday uses and identification uses in the language internal codebase.

The lang also officially uses only one file extension type, `.ayi`, with no other extension type supported.

We also have an official Language Mark (or Language Emoji, or other) representing AYI: `⁉️` (Unicode sequence: `U+2049 U+FE0F`).

## Creating Branches and PRs

Branch names must follow the naming convention associated with the target version. For example, suppose we are developing `v0.3`, with `v0.3-indev` as its development branch, and you want to contribute a cool new parser feature to this version.

First, fork the repository and create a branch named `v0.3-indev/feat/parser/coolfeature`. Then, make your changes, commit them, and submit a PR. We will certainly appreciate your contribution, especially if you follow the correct branch naming convention!
The branch name must follow this structure:

<version>/<type>/<component>/<change-name>

Where each component represents:

- version of the actual development branch
- `feat`, `fix`, `docs`, `tests`
- `parser`, `ast`, `lexer`, `runtime`, `types`, `builtinf`, `builtinm`, `repl`, `errors`, `json`, `fastvm`, `bigint`, `imports`
- your change name

## When Releasing AYI

This defines how areyou(an)idiot(?) should publish version tags and GitHub Releases.

### Goals

- keep releases predictable
- keep tags consistent
- make experimental releases explicit

### Tag Format

Repository releases should use Semantic Versioning tags:

- `v0.0.2`
- `v0.3.0`
- `v0.6.7`
- `v0.1-indev`
- `v0.2-indev.2`

Always prefix the version with `v`.

### When to Cut a Release

Releases should only be created from the main development branch. For example, if we are developing `v0.3`, the main development branch will be `v0.3-indev`. All changes intended for v0.3 must be made in this branch.

Once development of v0.3 is complete, the `v0.3-indev` branch can be merged into master, but only after:

1. all features planned for the release in `ROADMAP.md` were implemented/fixed/modified in a satisfactory way
2. CI is green
3. `CHANGELOG.md` has an entry for the release

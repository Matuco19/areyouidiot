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

Create a release only from `master`, after:

1. all features defined for the release in `ROADMAP.md` were implemented/fixed/modified in a satisfactory way
2. CI is green
3. `CHANGELOG.md` has an entry for the release

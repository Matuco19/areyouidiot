<center><img src="./assets/ayi-thumbnail-ythin.png" alt="areyouidiot logo" width="806"/></center>

# areyou(an)idiot (?)

[![Rust](https://img.shields.io/badge/rust-stable-orange.svg)](https://www.rust-lang.org) ![MATCO-OSS 2.0 LICENSE](https://img.shields.io/badge/Status-Experimental_InDev-red.svg)

A toy programming language that im making for fun. Maybe it will be production-ready one day, but hey, its just for fun for now. 

If you want to contribute, feel free to do so. But please, read [CONTRIBUTING.md](CONTRIBUTING.md) first, then open a pull request, and i will be happy to review it. Also look [AI Use](CONTRIBUTING.md#ai-use) prohibition and exceptions before contributing.

Documentation inside `/docs/` is extremely wip and was imported directly from NeutronScript docs, so ignore things that may not yet exist or be different from AYI, i will rework the docs later

## Current Status

areyouidiot is still very experimental and under active devlopment.

What we have on current `master` branch:

- Basic REPL and code runner
- Custom BigInt implementation
- Custom Regex Engine implementation (still working on it; very wip)
- Basic builtin modules (for now `os`, `json`, `math` and `time`)
- Basic builtin functions
- Still no documentation*
- Few code examples in `/examples/`
- Simple syntax highlighter-based vscode extension
- And others

*: im writing and redoing (because i imported the NeutronScript docs into the repo btw) the documentation, and so far we only have these files ready:

- [variable.md](./docs/Interpreter/variable.md)
- [syntax.md](./docs/Interpreter/syntax.md)
- [imports.md](./docs/Interpreter/imports.md)
- [patternMatching.md](./docs/Interpreter/patternMatching.md)
- [ANSICodes.md](./docs/Interpreter/ANSICodes.md)
- [slicing.md](./docs/Interpreter/slicing.md)

>[!WARNING]
> Note that an official CLI, binaries or others still doesnt exist yet, so be aware of that.

## Todo

See [ROADMAP.md](ROADMAP.md)

## Getting Started

### What do you need

- Rust Stable (min rustc version: `1.98`) (Nightly is not supported in this repo)
- Cargo

For now, AYI does not use any third-party dependencies, so it can be compiled completely offline 👍

### Download, Validate & Build

```bash
git clone https://github.com/Matuco19/areyouidiot.git
cd areyouidiot
cargo check
cargo test
cargo build --release
```

### Using it

You can create a simple file to test it, like `hello.ayi`.

```ayi
x = "hello world!"
print(x)
```

Then run it

```bash
./target/release/areyouidiot hello.ayi
```

See [/examples/](./examples/) directory to learn about the language.

### Projects Using AYI

Also see these awesome open-source projects using AYI (they can be interesting for studying the language):

- [ayi-calculator](https://github.com/Matuco19/ayi-calculator): Simple terminal calculator using areyouidiot lang

## License

![MATCO-OSS 2.0 LICENSE](https://img.shields.io/badge/LICENSE-MATCO_OSS_2.0-blue.svg)

This project is open-source and available under the [MATCO-OSS 2.0 LICENSE](https://matuco19.com/licenses/matco-2.0-oss). See the `LICENSE` file for details.

## Developer Information

areyou(an)idiot(?) is developed and maintained by **Matuco19**.

- Matuco19 Website: [matuco19.com](https://matuco19.com)  
- GitHub: [github.com/Matuco19](https://github.com/Matuco19)
- Discord Server: [discord.gg/Matuco19Server0](https://discord.gg/hp7yCxHJBw)

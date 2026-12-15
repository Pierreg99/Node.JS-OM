![OM.JS Omega Runtime](assets/omjs.svg)

# OM.JS — NODE OMEGA

An independently authored JavaScript-runtime research project. Not a Node.js fork, not a V8 wrapper, and not yet a Node.js replacement.

[Quickstart](#quickstart) · [Architecture](docs/ARCHITECTURE.md) · [Roadmap](docs/ROADMAP.md) · [Deutsch](docs/DE.md) · [Security](SECURITY.md)

## Quickstart

Install Rust 1.75+ and Cargo.

```sh
cargo test --locked
cargo run --locked -- examples/hello.js
```

Expected output: `42`.

## Foundation scope

Original Rust lexer, flat AST, typed bytecode compiler and bounded stack VM; numeric and string `let` bindings, arithmetic, partial Unicode, comments and `console.log`. No Node.js, npm, V8, or libuv runtime dependency. No filesystem/network API exposed to scripts. Not full ECMAScript: no functions, objects, modules, timers or general application compatibility yet.

The CI matrix is configured for Linux, Windows and macOS; passing results must be checked at the actual commit. Android, iOS and WASM are targets, not verified support.

## Status

Experimental 0.1.0 foundation; Wave 02 CI verified on Linux, Windows and macOS (29 tests per OS). Wave 03 adds a linear verifier, Unicode escapes and an independent scheduler primitive; new CI pending. [Wave 03 evidence](docs/WAVE-03.md). [Wave evidence](docs/WAVE-02.md) · [Masterclass EN](docs/MASTERCLASS-EN.md) · [Masterclass DE](docs/MASTERCLASS-DE.md). See the roadmap for 100 proposed milestones; no phase is accepted merely because code or a workflow exists. Repository name retained. Brand is a working proposal; trademark and licensing review pending.

Wave 04: lossless UTF-16 output API and bounded Node-reference differential fixtures. [Engineering evidence](docs/WAVE-04.md). New CI pending.

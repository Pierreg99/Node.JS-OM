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

Original Rust lexer and bounded recursive-descent evaluator; numeric `let` bindings, arithmetic, comments and `console.log`. No Node.js, npm, V8, or libuv runtime dependency. No filesystem/network API exposed to scripts. Not full ECMAScript: no functions, objects, strings, modules, timers or general application compatibility yet.

The CI matrix is configured for Linux, Windows and macOS; passing results must be checked at the actual commit. Android, iOS and WASM are targets, not verified support.

## Status

Experimental 0.1.0 foundation. See the roadmap for 100 proposed milestones; no phase is accepted merely because code or a workflow exists. Repository name retained. Brand is a working proposal; trademark and licensing review pending.

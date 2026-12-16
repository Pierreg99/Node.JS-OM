# OM.JS engineering masterclass — EN

1. Read source with bounded UTF-8 input; reject unsupported syntax instead of approximating silently.
2. Tokenize into typed tokens. Compare lexer behavior with ECMAScript reference fixtures before calling it compatible.
3. Build a flat AST arena. Verify precedence, unary depth and long left-associative chains.
4. Lower to typed stack instructions. Inspect compiler order and stack balance; externally loaded bytecode is forbidden until a verifier exists.
5. Execute with bounded instructions and text allocations. Rc shares immutable strings; this is not a tracing GC.
6. Run cargo test --locked and cargo run --locked -- examples/strings.js. Expected: OM.JS Ω 42.
7. Review [evidence and limitations](WAVE-02.md), [roadmap](ROADMAP.md), [security](../SECURITY.md). Advance only on actual tests.

Next labs: full Unicode/UTF-16, differential conformance, functions and frames, object graph GC, deterministic task queue, Node API contracts, platform adapters. Do not expose host I/O before capability and OS-isolation reviews.

## Wave 03 lab

Verify stack underflow, invalid opcode families and duplicate bindings before execution. Test Unicode scalar escapes and surrogate pairs; lone surrogates remain unsupported. The Rust scheduler processes microtasks before virtual timers; no JS promises or real timers yet. Run `cargo test --locked` for all 48 defined tests; accept results only after an actual run. [Evidence](WAVE-03.md).

## Wave 04

Use `evaluate_utf16` for lossless code units; the UTF-8 boundary replaces isolated surrogates. Run `cargo test --locked`, `cargo build --locked --release`, and `node tools/differential.mjs target/release/omjs` (Linux). Subset comparison only. [Evidence](WAVE-04.md).

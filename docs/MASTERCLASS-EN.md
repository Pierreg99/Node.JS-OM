# OM.JS engineering masterclass — EN

1. Read source with bounded UTF-8 input; reject unsupported syntax instead of approximating silently.
2. Tokenize into typed tokens. Compare lexer behavior with ECMAScript reference fixtures before calling it compatible.
3. Build a flat AST arena. Verify precedence, unary depth and long left-associative chains.
4. Lower to typed stack instructions. Inspect compiler order and stack balance; externally loaded bytecode is forbidden until a verifier exists.
5. Execute with bounded instructions and text allocations. Rc shares immutable strings; this is not a tracing GC.
6. Run cargo test --locked and cargo run --locked -- examples/strings.js. Expected: OM.JS Ω 42.
7. Review [evidence and limitations](WAVE-02.md), [roadmap](ROADMAP.md), [security](../SECURITY.md). Advance only on actual tests.

Next labs: full Unicode/UTF-16, differential conformance, functions and frames, object graph GC, deterministic task queue, Node API contracts, platform adapters. Do not expose host I/O before capability and OS-isolation reviews.

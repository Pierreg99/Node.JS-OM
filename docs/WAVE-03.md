# Master Wave 03 — verified baseline and bounded expansion

## Actual baseline
PR #1 is already merged as b7fc72cdf59a196edb7ec8d240b880cd49b31f8c; no merge by this wave. Continue open draft PR #2 at 81da3f01501c4427a0687002d87a759aef9a7c62 rather than duplicate work.

- [Wave 01 run 49445348833](https://github.com/Pierreg99/Node.JS-OM/actions/runs/49445348833): actual checkout d2e0249 (PR merge ref), 12/12 tests per OS, release builds and hello output assertion succeeded. Jobs Linux 152204953785, macOS 152204953482, Windows 152204953825.
- [Wave 02 run 49446149009](https://github.com/Pierreg99/Node.JS-OM/actions/runs/49446149009): actual checkout 3734d08 (PR merge ref); 15 unit + 14 integration tests per OS, release builds and hello assertion succeeded. Jobs Linux 152207724347, Windows 152207724768, macOS 152207724788. Logs read for all six jobs. No confirmed failure to repair.

## New code
- Linear bytecode verifier before execution: stack effects, opcode families, binding definitions and budgets. No branches, external bytecode, serialization or type-state analysis yet.
- Braced Unicode scalar escapes and adjacent escaped surrogate pairs. Lone surrogates still rejected, so this is not full UTF-16 JavaScript string semantics. Identifier rules still partial.
- Independent generic scheduler with bounded pending count, FIFO microtasks and stable virtual timers; caller must bound total work. No script bindings, Promise implementation, real timers, Node event-loop phases or OS I/O.
- 19 additional tests defined (6 verifier, 6 scheduler, 7 lexer); total 48 defined. New CI pending at authoring; local Rust toolchain absent. Existing dependency-free lockfile unchanged.

## Roadmap / security
Partial work in phases 02–03, 14, 31–33; previous partials remain. All 100 milestone gates remain open (no full milestone acceptance asserted). Next: UTF-16 code-unit representation, complete lexer grammar and reference differential harness; then functions/frames, heap/roots/tracing GC, scheduler integration, Node API subset and permission gates. No imported CryoPG code: integration requires pinned compatible interfaces and license verification. No Node/V8/libuv dependency; no new services, package publishing or merge. Rollback via revert of this wave commit on PR #2; never force push main.

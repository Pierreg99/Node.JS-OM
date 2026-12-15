# Wave 02: parser / AST / VM

## Evidence from Wave 01
PR #1 was already merged when this wave began. Base main b7fc72cdf59a196edb7ec8d240b880cd49b31f8c has the same tree as the Wave 01 head db68f38e7dcbed4a713834c0355f4b532974741b. [Run 49445348833](https://github.com/Pierreg99/Node.JS-OM/actions/runs/49445348833): all three jobs completed successfully. Logs confirm 12 tests passed per OS (Linux job 152204953785, macOS 152204953482, Windows 152204953825), release builds and hello output assertion 42. The PR workflow uses a merge ref; no claim that its checkout was the bare head. No merge performed by this wave.

## Implementation
Lexer supports decimal/exponent numbers, partial Unicode identifiers using Rust character predicates, quoted UTF-8 strings, selected escapes and block comments. This is not ECMAScript lexical conformance: identifier tables, combining marks, UTF-16 code units, surrogate pairs, templates, regex, ASI and numeric prefixes remain open. AST is a flat arena with postorder references; compiler traverses with an explicit work stack. Bytecode is internal typed instructions, not a public serialized format. VM uses a value stack, name table, reference-counted strings, instruction and cumulative text budgets. No general GC or object model; non-additive string arithmetic is rejected rather than pretending full JS coercion. Numeric formatting is Rust based except special cases.

Regression: preserve 12 original tests, add 14 integration and 3 VM tests (29 total defined). New CI results pending. Local Rust toolchain unavailable in authoring environment. No new dependencies, no new host capabilities. No proof of performance gains or production sandbox.

## Priority and gates
Phases 01, 06 and 96 have baseline evidence for their narrow foundation (not full milestones); 02, 03, 07, 11–14, 16, 20, 26, 77 are partial implementation or test work. All 100 milestone acceptance gates remain open pending explicit full criteria. Next: exact Unicode/UTF-16 semantics and differential reference fixtures, typed bytecode verifier and serialization, functions/frames, object heap and tracing GC, then deterministic microtasks/timers. Node bridge requires modules and capabilities first. Prioritize security ahead of FS/network.

Rollback: discard this unmerged feature branch or revert its commit; do not rewrite main. Cross-repository compatibility is not verified; no CryoPG code imported. No extra paid service, package publishing or unverified merge.

# Master Wave 04 — UTF-16 and reference fixtures

## Observed baseline
[Run 49446703261](https://github.com/Pierreg99/Node.JS-OM/actions/runs/49446703261), PR #2 head 28b68637; Linux and macOS logs show merge checkout 5d12828, 27 unit + 14 + 7 integration tests (48 per OS), release and hello smoke passed. Linux job 152209603255, macOS 152209603531. Windows job 152209602830: success, 48 passing tests in logs.

## Implementation
Token, AST, bytecode, VM values and raw output now carry UTF-16 code units. Concatenation preserves lone surrogates and can join surrogate halves. Public evaluate_utf16 returns raw units; legacy evaluate and CLI convert at the UTF-8 output boundary with replacement for isolated surrogates. Text allocation charges two bytes per code unit; this is a cumulative budget, not a process memory guarantee. String lexer supports hexadecimal/control escapes, identity escapes, line continuations and braced escapes with arbitrary leading zeros within the bounded source. Legacy numeric escapes remain unsupported. Three Wave 03 assertions intentionally change from rejecting valid JavaScript strings to accepting exact units; Wave 02 malformed escape case now uses invalid hex. All previous test slots remain; 12 new tests, 60 defined total.

Node reference is development-only: 12 bounded stdout differential fixtures, Linux CI uses existing runner Node, reports actual version. No Node runtime dependency. This is subset comparison, not full ECMAScript conformance or proof of raw UTF-16 by stdout (raw unit tests cover that separately). No Rust toolchain locally; new CI not yet verified.

## Open gates
Full Unicode identifier tables and escapes, lexical grammar, functions, frames, object heap, tracing GC and integrated JS event loop remain open. No CryoPG code imported without pinned compatibility and licensing. No phase fully accepted; all 100 gates remain open. No merge or extra paid service. Revert this wave commit for rollback.

## Explicit console divergence
Local Node v22.16.0 reference probe confirms `console.log(-0)` outputs `-0`, whereas ECMAScript `String(-0)` yields `0` and the established OM.JS output contract uses `0`. Preserve existing public behavior for now. Differential harness asserts 12 matching fixtures and separately checks this known divergence; it is not counted as parity. Full end-to-end harness remains pending CI.

# Architecture decision record 001

Goal: own JavaScript runtime, not a fork or a wrapper. Initial approach: Rust standard-library-only implementation; no dependencies on Node.js, V8 or libuv. The MVP evaluates while parsing, not via a separate AST or bytecode VM.

| Option | Independence (40%) | Delivery (30%) | Safety (20%) | Extensibility (10%) | Weighted /5 |
|---|---:|---:|---:|---:|---:|
| Original Rust interpreter | 5 | 4 | 4 | 4 | 4.4 |
| Embed existing JS engine | 1 | 5 | 4 | 4 | 3.1 |
| Original JIT first | 5 | 1 | 2 | 4 | 3.1 |

Scores are design judgments, not benchmarks. Choose interpreter first; evolve to AST, bytecode, VM, GC and optional JIT. Differential tests against reference ECMAScript engines are development checks only, not runtime dependencies.

Flow: CLI -> bounded UTF-8 input -> lexer -> recursive-descent evaluator -> buffered output. Parser limits: 64 nesting levels, 64 KiB input, 16,384 tokens. Limits are not a complete sandbox or a memory guarantee.

Acceptance: cargo test, release build and hello fixture on each desktop target. Future benchmark: measure cold startup, arithmetic throughput, peak RSS and correctness on identical fixtures against a pinned Node.js baseline. No performance superiority claimed.

Cross-project integration: propose versioned interfaces with Runtimes-OM, OMWebView and Orion; no coupling until contracts and licenses are verified.

## ADR 002 — current execution pipeline

Wave 02 replaced the original direct evaluator with flat AST, internal typed bytecode and a bounded stack VM. Wave 03 adds pre-execution linear verification and a separate virtual scheduler. The original ADR above is historical. Rc strings are not a tracing GC. Scheduler is not yet a JS event loop. See [Wave 03](WAVE-03.md).

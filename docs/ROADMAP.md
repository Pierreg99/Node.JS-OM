# OM.JS — 100 proposed engineering phases

Five sequential milestones per domain. Status: all acceptance gates pending until evidence is collected; the foundation includes partial implementations for lexer and parser plus CLI. Some later security gates must be advanced before exposing host capabilities.

| Phases | Area | Five milestones (in order) |
|---|---|---|
| 01–05 | Lex | numeric/identifier tokens; Unicode; strings/templates; lexical errors; conformance |
| 06–10 | Syntax | expressions; AST; statements/functions; classes/modules; parser conformance |
| 11–15 | Bytecode | IR; instruction set; compiler; verifier; serialization |
| 16–20 | VM | dispatch; frames; objects; exceptions; semantic differential tests |
| 21–25 | JIT | profiling; IR optimization; x86-64; ARM64; deoptimization tests |
| 26–30 | Memory | heap; roots; tracing; collection; stress/fuzz tests |
| 31–35 | Async | task queue; microtasks; timers; promises; event-loop conformance |
| 36–40 | FS | capability model; read; write; async I/O; containment tests |
| 41–45 | Net | permission model; TCP; UDP; DNS; network isolation |
| 46–50 | HTTP | parser; server; client; TLS integration; protocol tests |
| 51–55 | Crypto | threat model; vetted provider; random; hash/signature APIs; vectors |
| 56–60 | Workers | isolation; messaging; pools; cancellation; race tests |
| 61–65 | Modules | resolver; ESM; CommonJS; caching; interop tests |
| 66–70 | Pack | manifest; lockfile; registry; integrity; reproducibility |
| 71–75 | Bridge | Node API inventory; process/buffer; events/streams; compat harness; report |
| 76–80 | Guard | deny-default; quotas; OS isolation; audit; adversarial review |
| 81–85 | Native | versioned ABI; FFI; plugin signing; target adapters; ABI tests |
| 86–90 | Studio | workspace; editor; runner; accessibility; integration |
| 91–95 | Inspector | protocol; debugger; CPU profile; memory profile; verification |
| 96–100 | Deploy | desktop artifacts; Android; iOS; WASM; reproducible release review |

Critical path: lexer/parser -> AST -> bytecode/VM -> object model/GC -> async and modules. Host permissions and resource limits precede host I/O. JIT is optional until correctness and measured demand. Package installs must not execute scripts by default. Each wave requires a reviewable diff, regression evidence, rollback point, and no unverified merges.

Foundation CI: three hosted desktop targets, ten-minute job timeout, read-only permissions. No paid services or deployment in this branch.

Current evidence and partial work: [Wave 03](WAVE-03.md). All 100 full acceptance gates remain open; prioritize correctness and security before JIT or host APIs.

Wave 04 advances partial phases 02–05 and 20 with UTF-16 values and subset differential fixtures; all full gates remain open. [Evidence](WAVE-04.md).

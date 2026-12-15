# OM.JS Engineering Masterclass — DE

1. UTF-8-Eingabe begrenzen; nicht unterstützte Syntax explizit ablehnen.
2. Typisierte Tokens erzeugen; ECMAScript-Konformität mit Referenzfällen prüfen.
3. Flachen AST aufbauen; Operatorpriorität, unäre Tiefe und lange Ausdrucksketten testen.
4. In typisierte Stack-Instruktionen übersetzen; externen Bytecode erst nach Verifier zulassen.
5. Instruktions- und Textbudgets einhalten. Rc teilt unveränderliche Strings; noch kein Tracing-GC.
6. cargo test --locked und cargo run --locked -- examples/strings.js ausführen. Erwartet: OM.JS Ω 42.
7. [Nachweise](WAVE-02.md), [Roadmap](ROADMAP.md), [Sicherheit](../SECURITY.md) prüfen.

Nächste Labs: Unicode/UTF-16, Differenztests, Funktionen und Frames, Objektgraph-GC, deterministische Task Queue, Node-API-Verträge und Plattformadapter. Host-I/O erst nach Capability- und Isolationsprüfung.

## Wave 03 Lab

Prüfe Stack-Unterlauf, ungültige Opcode-Familien und doppelte Bindungen vor der Ausführung. Teste Unicode-Skalar-Escapes und Surrogatpaare; einzelne Surrogate bleiben bewusst offen. Der Rust-Scheduler führt Mikroaufgaben vor virtuellen Timern aus; noch keine JS-Promises oder echte Timer. Mit `cargo test --locked` alle 48 definierten Tests ausführen; Ergebnisse erst nach tatsächlichem Lauf akzeptieren. [Nachweise](WAVE-03.md).

## Wave 04

`evaluate_utf16` liefert Codeeinheiten verlustfrei; UTF-8-Ausgabe ersetzt einzelne Surrogate erst an der Host-Grenze. `cargo test --locked`, `cargo build --locked --release`, `node tools/differential.mjs target/release/omjs` (Linux) prüfen die Teilmenge. Keine vollständige ECMAScript-Konformität. [Nachweise](WAVE-04.md).

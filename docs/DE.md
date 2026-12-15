# OM.JS — Deutsch

Eigenständig entwickelte experimentelle JavaScript-Runtime in Rust. Keine Node.js-, V8- oder libuv-Laufzeitabhängigkeit.

Start: `cargo test --locked` und `cargo run --locked -- examples/hello.js`. Erwartet: 42.

Der Prototyp unterstützt numerische Variablen, Rechenoperationen, Kommentare und console.log. Noch keine vollständige ECMAScript- oder Node.js-Kompatibilität. Skripte besitzen keine Dateisystem- oder Netzwerk-API. Eingabe-, Token- und Verschachtelungslimits sind keine vollständige Sandbox.

[Architektur](ARCHITECTURE.md) · [100 Phasen](ROADMAP.md) · [Sicherheit](../SECURITY.md) · [README](../README.md)

Zielplattformen: Windows, Linux, macOS, Android, iOS und Web/WASM. Nur tatsächliche Build- und Testnachweise begründen Plattformfreigaben.

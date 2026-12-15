# Eulenwerk

> **Status:** Früher Prototyp. Schnittstellen und Funktionen können sich noch ändern.

Freie, browserbasierte Lern-Workbench für bildungsorientierte Programmiersprachen (Lizenz: `GPL-3.0-or-later`).

**Repository:** https://github.com/VikingOwl91/eulenwerk

## Merkmale

- **Browser-first & Zero-Install:** Läuft komplett lokal im Browser über WebAssembly, ohne Backend, ohne Accounts und ohne Installation.
- **Sprachunabhängige Architektur:** Trennung in Workbench-Kern (`wb-*`) und austauschbare Sprach-Provider. Erster Provider ist **EOS** (`eos1`, `eos2`, `eos3`) als Clean-Room-Implementierung nach öffentlicher Dokumentation.
- **Startseite & Project-CRUD:** Projekte werden lokal im Browser (`IndexedDB`) gespeichert, über `#/p/<id>` verlinkt (Refresh-fest) und lassen sich als `.eos` exportieren oder importieren (UTF-8 und Windows-1252).
- **Editor-Hilfen:** Live-Linting, deterministische Autovervollständigung (aus Symboltabelle und Klassenkatalog), Objektinspektor, Klassenkatalog und eingebaute Sprachdokumentation.
- **Barrierefrei & anpassbar:** Tastaturbedienung, `System` / `Hell` / `Dunkel` als Farbschema.

## Schnellstart

Voraussetzungen: Rust-Toolchain mit Target `wasm32-unknown-unknown` und Python 3 (oder ein beliebiger statischer Webserver).

```bash
./scripts/build-wasm.sh
python3 -m http.server -d web 8080
```

Danach `http://localhost:8080` im Browser öffnen.

## Tests & CLI

```bash
cargo test --offline
cargo run --release -p wb-cli -- check-dir web/packages/starter-eos --provider eos3
```

## Projektstruktur

- `crates/wb-core`: Generische Traits (`LanguageProvider`, `RuntimeSession`), Szenen-DTOs (`Scene2D`), `LanguageDoc`, `CompletionItem`.
- `crates/wb-registry`: Provider-Registry.
- `crates/wb-cli`: Kommandozeilenwerkzeug (`providers`, `catalog`, `docs`, `complete`, `run`, `check-dir`).
- `crates/wb-wasm`: C-ABI-Brücke nach WebAssembly.
- `providers/eos-lang`, `providers/eos`: EOS-Dialekte (`eos1`, `eos2`, `eos3`), 2D-Laufzeit, Katalog, Sprachdoku und Vervollständigung.
- `web/`: Statische Web-App (Vanilla JS + HTML5 Canvas) inkl. Clean-Room-Starterpaket (`web/packages/starter-eos/`).
- `docs/`: [Vision](docs/VISION.md), [Architektur](docs/ARCHITECTURE.md), [EOS-Spezifikation](docs/providers/eos.md).

## Lizenz

Dieses Projekt steht unter der **GNU General Public License v3.0 or later** (`GPL-3.0-or-later`). Siehe [LICENSE](LICENSE).

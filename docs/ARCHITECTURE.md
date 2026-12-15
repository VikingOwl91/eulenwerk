# Eulenwerk: Architektur

## Aufbau des Workspace

```
eulenwerk/
  LICENSE                     GPL-3.0-or-later
  Cargo.toml                  Rust-Workspace ohne externe Crates (nur std)
  crates/
    wb-core/                  Generische Traits (LanguageProvider, RuntimeSession),
                              Scene2D-DTOs, LanguageDoc, CompletionItem, JSON-Schreiber
    wb-registry/              Zentrale ProviderRegistry
    wb-cli/                   CLI (providers, catalog, docs, complete, run, check-dir)
    wb-wasm/                  Generische C-ABI-Brücke nach WebAssembly
  providers/
    eos-lang/                 Lexer, Parser, AST, 2D-Welt, Completion, Statement-Frame-VM
    eos/                      Provider eos1, eos2, eos3, Katalog & Sprachdoku
  scripts/
    build-wasm.sh             Baut wb_wasm.wasm nach web/pkg/
  web/
    index.html, style.css
    packages/starter-eos/     Clean-Room-Starterpaket
    src/
      app.js                  Einstieg, Theme-Umschalter, Router-Anbindung
      router.js               Hash-Routing (#/ und #/p/<id>)
      storage.js              Project CRUD in IndexedDB (mit localStorage-Fallback)
      theme.js                dark / light / system (Default)
      wasm.js                 WASM-Lader und JSON-Wrapper
      canvas2d.js             Interaktiver 2D-Canvas-Renderer
      views/home.js           Startseite (Neu, Import, Starter, Meine Projekte)
      views/workspace.js      Editor, Live-Linting, Vervollständigung, Inspektor, Katalog, Doku
```

## WASM C-ABI (`wb-wasm`)

- `wasm_alloc(len)`, `wasm_free(ptr, len)`
- `wb_result_ptr()`, `wb_result_len()`
- `wb_list_providers()`
- `wb_catalog(provider)`
- `wb_docs(provider)`
- `wb_lint(provider, src)`
- `wb_complete(provider, src, line, col)`
- `wb_session_create(provider, src) -> handle`
- `wb_session_step(handle, max_steps)`, `wb_session_state(handle)`, `wb_session_destroy(handle)`

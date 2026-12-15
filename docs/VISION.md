# Eulenwerk: Vision

## Idee

**Eulenwerk** ist eine freie, browserbasierte Lern-Workbench für bildungsorientierte Programmiersprachen (Lizenz: `GPL-3.0-or-later`). Die Architektur ist bewusst sprachunabhängig gehalten: Der erste integrierte Sprach-Provider ist **EOS** (`eos1`, `eos2`, `eos3`), weitere wie Robot Karol, Turtle oder Mini-Python lassen sich als eigene Provider andocken.

## Prinzipien

1. **Browser-first & Zero-Install:** Läuft auf PC, Mac, Linux, Chromebook, iPad und Handy ohne lokale Laufzeitumgebung. Projekte liegen im Browser-Storage (`IndexedDB`) und lassen sich als Datei exportieren.
2. **Local-First & Zero-Account:** Keine Konten, kein Backend, keine Schülerdaten auf fremden Servern. Damit entfallen IAM, RBAC und Auftragsverarbeitung.
3. **Clean-Room Open Source:** Alle Provider entstehen ausschließlich aus öffentlicher Dokumentation und beobachtbarem Verhalten, ohne Übernahme fremden Codes.
4. **Zwei Schichten:**
   - **Language Provider** (Code, kuratiert): Parser, Laufzeit, Linting, deterministische Autovervollständigung, Klassenkatalog und Sprachdokumentation.
   - **Content Packages** (nur Daten): Starterpakete, Arbeitsblätter oder optional lokal importierte Beispielprogramme ohne ausführbaren Fremdcode.

## Roadmap

| Phase | Inhalt | Stand |
|---|---|---|
| 0 | Lokale Referenz-Snapshots (`v1/`, `v2/`, nicht im Git-Repo) | fertig |
| 1 | Eulenwerk-Kern (`wb-*`), EOS-Provider (`eos1`/`eos2`/`eos3`), Startseite, Project-CRUD, URL-Routing, Theme, Live-Linting & Vervollständigung, Sprachdoku | dieses Repo |
| 2 | Time-Travel-Debugger, Klassendiagramme & Struktogramme aus dem AST, visueller Formen-Katalog (wie EOS 2) zum Einfuegen von Objekten/Vorlagen, Barrierefreiheit fuer stark Sehbehinderte & Blinde ([ACCESSIBILITY.md](ACCESSIBILITY.md)), Offline-PWA | offen |
| 3 | Weitere Provider (z. B. Gitterwelt / Roboter im Stil von Robot Karol) | offen |

# Lighthouse Quick-Wins (Stand 2026-12-15)

Basis: Lighthouse 13.6.0 auf `https://eulenwerk.nachtigall.dev/` (Startseite `#/`).

| Kategorie | Mobile | Desktop |
|---|---:|---:|
| Performance | 0.94 | 1.00 |
| Accessibility | 0.98 | 0.98 |
| Best Practices | 0.96 | 0.96 |
| SEO | 0.90 | 0.90 |
| Agentic Browsing | 0.99 | 1.00 |

## Offene Kleinigkeiten fuer 4x 1.00

1. **Main-Landmark (`landmark-one-main`, Accessibility)**
   - Ursache: In `web/index.html` sitzt `<main id="view-workspace" hidden>` nur auf der Workspace-Ansicht. Auf `#/` und `#/about` gibt es dadurch kein sichtbares `<main>`.
   - Fix: `<div id="main-content" tabindex="-1">` zu `<main id="main-content" tabindex="-1">` machen und `#view-workspace` auf `<div id="view-workspace" ...>` umstellen. Pruefen, ob `web/style.css` irgendwo `main` als Tag-Selektor nutzt.

2. **Fehlendes Favicon (`errors-in-console`, Best Practices)**
   - Ursache: `GET /favicon.ico` liefert `404`.
   - Fix: Inline-SVG-Icon als `<link rel="icon" type="image/svg+xml" href="data:image/svg+xml,...">` in `<head>` von `web/index.html` ergaenzen (oder `web/favicon.svg` ablegen).

3. **Meta-Description (`meta-description`, SEO)**
   - Ursache: Kein `<meta name="description">` in `web/index.html`.
   - Fix: Kurze deutsche Beschreibung in `<head>` ergaenzen.

## Hinweise zu den uebrigen Meldungen im Report

- `unminified-javascript` und `unused-javascript` stammen aus der aktiven Bitwarden-Browsererweiterung (`chrome-extension://nngceckbapebfimnlniiiahkandclblb/...`), nicht aus Eulenwerk. Fuer saubere Messungen im Inkognito-Profil ohne Extensions testen.
- `render-blocking-insight` betrifft ausschliesslich `style.css` (ca. 3,3 KiB). Fuer den Prototyp vernachlaessigbar.

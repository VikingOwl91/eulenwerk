# Barrierefreiheit (Konzept fuer stark Sehbehinderte und Blinde)

Eulenwerk orientiert sich an WCAG 2.2 AA+ und soll fuer Lernende mit starker Sehbehinderung oder Blindheit vollstaendig ohne Maus und ohne visuelles Zeichenfenster nutzbar sein. Die folgenden Punkte stammen aus konkretem Unterrichtsbedarf und bilden die Basis fuer die naechste Ausbaustufe.

## 1. Nicht-visuelle Wahrnehmung des Zeichenfensters

- **Textuelle Szenenbeschreibung (`aria-live` + Shortcut):** Per Tastenkombination (und optional automatisch nach Programmende) wird der aktuelle Zustand der 2D-Szene aus dem WASM-Inspektor verstaendlich zusammengefasst und ueber eine `aria-live="polite"`-Region vorgelesen (z. B. Objektname, Typ, Position/Groesse, Fuellfarbe, Sichtbarkeit und Schrittzahl).
- **Sofort-Ausfuehrung ohne Animation:** Ueber `prefers-reduced-motion` sowie einen eigenen Schalter ("Ohne Animation ausfuehren") laeuft das Programm bis zum Endzustand durch, ohne Screenreader waehrend langer Schleifen mit Zwischenstaenden zu ueberfluten.
- **Akustisches Feedback (opt-in):** Optionaler dezenter Signalton bei Laufzeitfehlern, Programmende oder Turtle-Schritten ueber die Web Audio API (Standard: aus).

## 2. Durchgaengige Tastaturbedienung und Shortcuts

- **Sprung-Shortcuts zwischen Bereichen:** Direkte Tasten fuer den Sprung in Editor, Meldungsliste, Zeichenfenster, Objektinspektor, Katalog, Sprachdoku sowie fuer Start, Schritt und Zuruecksetzen.
- **Shortcut-Hilfe im UI:** Ein per Taste (z. B. `F1` oder `Alt+H`) oeffnender, screenreader-tauglicher Dialog listet alle aktiven Tastenkombinationen.
- **Fehlermeldung zu Codezeile:** Ein `Enter` auf einem Eintrag in "Meldungen" setzt Fokus und Cursor direkt auf die betroffene Zeile im Editor.
- **Autovervollstaendigung fuer Screenreader:** Saubere `aria-activedescendant`-Fuehrung mit Ansage von Trefferanzahl, Signatur und Typ.

## 3. Low-Vision (starkes Restsehvermoegen)

- **High-Contrast-Design:** Zusaetzliches Theme "Hoher Kontrast" neben Hell, Dunkel und System (maximaler Text-/Randkontrast, mindestens 3px Fokusrahmen).
- **Unabhaengige Schrift- und Canvas-Skalierung:** Eigene Groessenregelung fuer Editor und UI-Text (ohne Layout-Abbruch bei 200 %+ Zoom) sowie optional dickere Linien und groessere Achsenbeschriftung im Zeichenfenster.
- **Tastaturbedienbarer visueller Formenkatalog:** Der geplante visuelle Katalog fuer EOS-2-Formen (Rechteck, Kreis, Dreieck, Turtle, Gruppe usw.) wird vollstaendig per Tastatur waehl- und einfuegbar gebaut, inklusive klarer Textbeschreibungen.

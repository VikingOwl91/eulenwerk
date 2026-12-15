# EOS Sprachspezifikation (Arbeitsstand)

Quellen: die öffentlichen Seiten `programme:eos:sprachumfang` (EOS 1) und "Unterschiede Eos2 zu Eos" (EOS 2), dazu das beobachtbare Verhalten der Beispielprogramme. Es wurde kein EOS2-Code gelesen oder dekompiliert. Alles, was dort nicht steht, ist eine **Annahme** und als solche markiert.

## 1. Lexik

- Groß- und Kleinschreibung ist egal (Schlüsselwörter, Bezeichner, Methoden).
- Umlaute haben ASCII-Alternativen: `ä=ae ö=oe ü=ue ß=ss`. Also sind `füllfarbe` und `fuellfarbe`, `weiß` und `weiss`, `zurück` und `zurueck` gleich. Intern wird beim Vergleichen normalisiert, der Originalname bleibt für die Anzeige erhalten.
- Kommentare: `// bis Zeilenende`.
- Zeilenenden sind egal. Anweisungen brauchen kein Trennzeichen, mehrere pro Zeile sind erlaubt: `f.zeichne(r) f.zeichne(k)`.
- Zahlen: `42`, `3.14` (Dezimalpunkt). Zeichenketten: `'text'` oder `"text"`.
- Farben: Namen (`rot`, `hellgrün`, ...) oder `#RRGGBB` / `#RRGGBBAA`. In EOS 1 gibt es nur Namen.
- Dateikodierung: EOS 2 nutzt UTF-8, EOS 1 nutzt ISO-8859-1/Windows-1252. Der Importer erkennt beides (erst UTF-8, sonst Windows-1252).

## 2. Anweisungen

```
a, b: Typ                       // Deklaration (Typ: Integer, Real, String, Boolean oder Klasse)
x := ausdruck                   // Zuweisung (auch mit =)
objekt.eigenschaft := wert      // gleichbedeutend mit objekt.eigenschaftSetzen(wert)
objekt.methode(args)            // Aufruf
wenn bedingung dann ... [sonst ...] *wenn
wiederhole n mal ... *wiederhole
wiederhole immer ... *wiederhole
wiederhole solange bedingung ... *wiederhole
für objekt ... *für            // Methoden und Eigenschaften ohne Präfix wirken auf objekt
methode name(p: Typ, ...)[: Ergebnistyp] ... ende            // EOS 1
methode name(p: Typ, ...)[: Ergebnistyp] ... *methode        // EOS 2 und 3
```

- Parameter: `var p: Typ` übergibt als Referenz. `i, j: integer` fasst Namen zusammen. Trenner ist `;` (EOS 1) bzw. `,` (EOS 2).
- Rückgabewert: im Methodenrumpf wird `ergebnis` zugewiesen (nur EOS 2 und 3).
- Methoden dürfen vor ihrer Definition aufgerufen werden und rekursiv sein.
- EOS 2 und 3 kennen zusätzlich `programm ... *programm` und `anweisung ... *anweisung` (Alias für `methode`).
- Operatoren: `+ - * /`, Vergleiche `= <> < <= > >=`, `und`, `oder`, `nicht`. `/` rechnet immer mit Real.
- Eine Zahl vom Typ Real, die einer Integer-Variablen zugewiesen wird, wird abgeschnitten (**Annahme**, das Original ist hier vermutlich strenger).

## 3. Eingebaute Funktionen

`round(Real): Integer`, `trunc(Real): Integer`, `zufall(von, bis): Integer` (beide inklusive), `abs`, `sqrt`, `sin`, `cos`, `tan`, `arctan` (Winkel in Grad).

## 4. Koordinaten und Einheiten

Kartesisch, Ursprung in der Fenstermitte, `+x` nach rechts, `+y` nach oben. Winkel in Grad, positiv gegen den Uhrzeigersinn. EOS 1 rechnet in Pixeln, EOS 2 in mm. Der Prototyp zeichnet beides in denselben abstrakten Einheiten, das Zeichenfenster zoomt.

## 5. Dialekte

| Merkmal | `eos1` | `eos2` | `eos3` |
|---|---|---|---|
| Methodenende | `ende` | `*methode` | beides |
| Parametertrenner | `;` | `,` | beides |
| Drehpunkt (Formen, Gruppen) | Mitte der Bounding Box | Schwerpunkt | Schwerpunkt |
| Hex-Farben `#RRGGBB` | nein | ja | ja |
| `fenster` ohne Deklaration | nein | ja | ja |
| `ergebnis` | nein | ja | ja |
| `programm`, `anweisung` | nein | ja | ja |

Der Prototyp akzeptiert in jedem Dialekt auch die jeweils andere Schreibweise, meldet aber eine **Warnung**, wenn sie nicht zum gewählten Dialekt passt. Das Verhalten (Drehpunkt) folgt dem Dialekt.

**Bewusste Abweichungen des Prototyps:**
- Gruppen speichern ihre Kinder in Gruppenkoordinaten und besitzen eine eigene Transformation. Dieses Modell gilt in allen Dialekten.
- Ein Rechteck wird immer über seine vier Kanten gespeichert. Größenänderungen über `breite` und `höhe` wirken symmetrisch um die Mitte.
- `spiegleX` spiegelt an der senkrechten, `spiegleY` an der waagerechten Achse durch den Drehpunkt (**Annahme**).
- Die Einheit `mm` aus EOS 2 wird nicht umgerechnet, alte EOS-1-Programme erscheinen daher in der Größe wie dort.

## 6. Standardklassen (2D)

Jedes Setzen geht auch als Eigenschaft: `r.füllfarbe := gelb` entspricht `r.füllfarbeSetzen(gelb)`.

| Klasse | Eigenschaften und Methoden (Auswahl) |
|---|---|
| `Fenster` | `name`, `hintergrundfarbe`, `gitterfarbe`, `gitterEin()`, `gitterAus()`, `zeichne(objekt)`, `leeren()` |
| `Rechteck`, `Quadrat` | `links`, `rechts`, `oben`, `unten`, `breite`, `höhe`, `mittex`, `mittey`, `eckenSetzen(l, o, r, u)`, `linksObenSetzen(x, y)`, `rechtsUntenSetzen(x, y)`, `mittelpunktSetzen(x, y)` |
| `Kreis` | `radius`, `mittex`, `mittey`, `mittelpunktSetzen(x, y)` |
| `Ellipse` | `radiusx`, `radiusy`, `mittex`, `mittey`, `mittelpunktSetzen(x, y)` |
| `Dreieck` | `eckenSetzen(x1, y1, x2, y2, x3, y3)` |
| `Linie` | `endPunkteSetzen(x1, y1, x2, y2)`, `farbe`, `linienstärke`, `linienart` |
| `Textfeld` | `zeileHinzufügen(text)`, `text`, `schriftgröße`, `schriftfarbe`, `ausrichtungHorizontal`, `ausrichtungVertikal`, `durchsichtig` |
| `Turtle` | `vor(n)`, `zurück(n)`, `linksDrehen(w)`, `rechtsDrehen(w)`, `links(w)`, `rechts(w)`, `stiftAuf()`, `stiftAb()`, `farbe`, `linienstärke`, `füllart`, `füllfarbe`, `zentrumSetzen(x, y)`, `turtleSichtbar` |
| `Gruppe` | `kopiere(objekt)`, `schlucke(objekt)`, `verschieben`, `drehen`, `strecken`, `spiegleX()`, `spiegleY()` |
| `Grafik` | `ladeBild(datei)`, `breite`, `höhe`, `bildEinpassen()`, `bildStrecken()`, `bildAbschneiden()` (im Prototyp nur ein Platzhalterrahmen) |

Gemeinsam für alle Formen: `verschieben(dx, dy)`, `verschiebenNach(x, y)`, `drehen(winkel)`, `strecken(faktor)`, `sichtbar`, `füllfarbe`, `füllart` (`ausgemalt`, `durchsichtig`, `schraffiert`, `kariert`), `randfarbe`, `randstärke`, `randart` (`durchgezogen`, `gestrichelt`, `gepunktet`, `unsichtbar`).

`Gruppe.kopiere(x)` legt eine Kopie in die Gruppe. `Gruppe.schlucke(x)` verschiebt das Original in die Gruppe (es wird dann nur noch über die Gruppe gezeichnet).

Noch nicht enthalten: `Welt` und `Roboter` (Robot-Karol-Erweiterung), Bilder laden, Diagramme.

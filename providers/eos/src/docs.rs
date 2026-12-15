//! Strukturierte Sprachdokumentation für EOS 1, EOS 2 und EOS 3.

use eos_lang::Dialect;
use wb_core::{DocExample, DocSection, LanguageDoc};

fn ex(title: &str, code: &str) -> DocExample {
    DocExample { title: title.into(), code: code.into() }
}

fn sec(title: &str, body: &str, examples: Vec<DocExample>) -> DocSection {
    DocSection { title: title.into(), body: body.into(), examples }
}

pub fn docs_for(dialect: Dialect) -> LanguageDoc {
    let (title, summary, method_note) = match dialect {
        Dialect::Eos1 => (
            "EOS 1 Sprachreferenz",
            "Klassischer EOS-Dialekt: Methoden enden mit 'ende', Parameter werden mit ';' getrennt, Farben über Namen.",
            "Methoden werden mit 'methode name(p: Typ; q: Typ) ... ende' definiert. Rückgabewerte und Hex-Farben gibt es erst ab EOS 2.",
        ),
        Dialect::Eos2 => (
            "EOS 2 Sprachreferenz",
            "Moderner EOS-Dialekt: '*methode', Parameter mit ',', Hex-Farben '#RRGGBB', Rückgabewert über 'ergebnis' und vordefiniertes 'fenster'.",
            "Methoden enden mit '*methode' und können über ': Ergebnistyp' und die Variable 'ergebnis' Werte zurückgeben.",
        ),
        Dialect::Eos3 => (
            "EOS 3 Sprachreferenz",
            "Tolerante Obermenge von EOS 1 und EOS 2: unterstützt beide Methodenenden, ',' und ';' sowie alle 2D-Klassen.",
            "Akzeptiert sowohl '*methode' als auch 'ende' sowie ',' und ';' als Parametertrenner ohne Warnung.",
        ),
    };

    let method_example = if dialect == Dialect::Eos1 {
        ex(
            "Methode mit var-Parameter",
            "methode schiebe(var x: Integer; dx: Integer)\n  x := x + dx\nende",
        )
    } else {
        ex(
            "Methode mit Rückgabewert",
            "methode verdoppeln(n: Integer): Integer\n  ergebnis := n * 2\n*methode",
        )
    };

    LanguageDoc {
        title: title.into(),
        summary: summary.into(),
        sections: vec![
            sec(
                "Grundregeln & Variablen",
                "Groß- und Kleinschreibung sowie Umlaute (ä/ae, ö/oe, ü/ue, ß/ss) sind gleichwertig. Kommentare beginnen mit '//'. Basistypen sind Integer, Real, String und Boolean; dazu kommen Grafikklassen wie Rechteck, Kreis, Dreieck, Linie, Textfeld, Turtle und Gruppe.",
                vec![ex(
                    "Deklaration und Zuweisung",
                    "k1, k2: Kreis\nzaehler: Integer\nzaehler := 10\nk1.radius := 20\nk1.füllfarbe := hellblau",
                )],
            ),
            sec(
                "Kontrollstrukturen",
                "Verzweigungen mit 'wenn ... dann ... [sonst ...] *wenn', Schleifen mit 'wiederhole <n> mal', 'wiederhole solange <Bedingung>' und 'wiederhole immer'. Mit 'für <objekt> ... *für' gelten Befehle ohne Präfix direkt für dieses Objekt.",
                vec![ex(
                    "Schleife und Bedingung",
                    "wiederhole 4 mal\n  t.vor(50)\n  t.linksDrehen(90)\n*wiederhole\nwenn zaehler > 5 dann zaehler := 0 *wenn",
                )],
            ),
            sec("Methoden", method_note, vec![method_example]),
            sec(
                "Funktionen & Farben",
                "Eingebaute Funktionen: round, trunc, zufall(von, bis), abs, sqrt, sin, cos, tan, arctan (Winkel in Grad). Farben: schwarz, weiß, rot, grün, blau, gelb, hellblau, hellgrün, grau, braun, orange, gold (ab EOS 2 auch #RRGGBB).",
                vec![ex(
                    "Kreisbewegung mit sin/cos",
                    "i := 0\nwiederhole 360 mal\n  k.mittex := round(40 * cos(i))\n  k.mittey := round(40 * sin(i))\n  i := i + 1\n*wiederhole",
                )],
            ),
            sec(
                "Koordinatensystem",
                "Der Ursprung (0, 0) liegt in der Fenstermitte. +x zeigt nach rechts, +y nach oben. Winkel werden in Grad gegen den Uhrzeigersinn gemessen.",
                vec![],
            ),
        ],
    }
}

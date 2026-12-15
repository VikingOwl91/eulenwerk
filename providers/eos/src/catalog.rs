//! Klassenkatalog für Editor-Hilfe und Referenz.

use wb_core::{CatalogClass, CatalogMember};

fn m(name: &str, signature: &str, doc: &str) -> CatalogMember {
    CatalogMember { name: name.into(), signature: signature.into(), doc: doc.into() }
}

fn class(name: &str, parent: Option<&str>, doc: &str, methods: Vec<CatalogMember>, properties: Vec<CatalogMember>) -> CatalogClass {
    CatalogClass { name: name.into(), parent: parent.map(|p| p.into()), doc: doc.into(), methods, properties }
}

fn shape_methods() -> Vec<CatalogMember> {
    vec![
        m("verschieben", "verschieben(dx, dy)", "Verschiebt das Objekt um dx nach rechts und dy nach oben."),
        m("verschiebenNach", "verschiebenNach(x, y)", "Setzt die Mitte des Objekts auf (x, y)."),
        m("drehen", "drehen(winkel)", "Dreht das Objekt um den Drehpunkt, in Grad gegen den Uhrzeigersinn."),
        m("strecken", "strecken(faktor)", "Vergrößert oder verkleinert das Objekt um den Drehpunkt."),
        m("spiegleX", "spiegleX()", "Spiegelt an der senkrechten Achse durch den Drehpunkt."),
        m("spiegleY", "spiegleY()", "Spiegelt an der waagerechten Achse durch den Drehpunkt."),
    ]
}

fn shape_props() -> Vec<CatalogMember> {
    vec![
        m("sichtbar", "Boolean", "Ob das Objekt gezeichnet wird."),
        m("füllfarbe", "Farbe", "Farbe der Fläche."),
        m("füllart", "ausgemalt | durchsichtig | schraffiert | kariert", "Wie die Fläche gefüllt wird."),
        m("randfarbe", "Farbe", "Farbe des Rands."),
        m("randstärke", "Real", "Dicke des Rands."),
        m("randart", "durchgezogen | gestrichelt | gepunktet | unsichtbar", "Linienart des Rands."),
        m("links", "Real", "Linke Kante."),
        m("rechts", "Real", "Rechte Kante."),
        m("oben", "Real", "Obere Kante."),
        m("unten", "Real", "Untere Kante."),
        m("mittex", "Real", "x-Koordinate der Mitte."),
        m("mittey", "Real", "y-Koordinate der Mitte."),
    ]
}

fn with(mut a: Vec<CatalogMember>, b: Vec<CatalogMember>) -> Vec<CatalogMember> {
    a.extend(b);
    a
}

pub fn catalog_2d() -> Vec<CatalogClass> {
    vec![
        class(
            "Fenster",
            None,
            "Die Zeichenfläche. In EOS 2 und 3 gibt es sie schon als Variable `fenster`.",
            vec![
                m("zeichne", "zeichne(objekt)", "Zeigt das Objekt im Fenster (oben auf)."),
                m("gitterEin", "gitterEin()", "Schaltet das Koordinatengitter ein."),
                m("gitterAus", "gitterAus()", "Schaltet das Koordinatengitter aus."),
                m("leeren", "leeren()", "Blendet alle Objekte aus."),
            ],
            vec![
                m("name", "String", "Titel des Fensters."),
                m("hintergrundfarbe", "Farbe", "Hintergrundfarbe."),
                m("gitterfarbe", "Farbe", "Farbe des Gitters."),
            ],
        ),
        class(
            "Rechteck",
            None,
            "Ein achsenparalleles Rechteck.",
            with(
                shape_methods(),
                vec![
                    m("eckenSetzen", "eckenSetzen(links, oben, rechts, unten)", "Setzt alle vier Kanten."),
                    m("linksObenSetzen", "linksObenSetzen(x, y)", "Verschiebt die linke obere Ecke nach (x, y)."),
                    m("rechtsUntenSetzen", "rechtsUntenSetzen(x, y)", "Verschiebt die rechte untere Ecke nach (x, y)."),
                    m("mittelpunktSetzen", "mittelpunktSetzen(x, y)", "Verschiebt die Mitte nach (x, y)."),
                ],
            ),
            with(shape_props(), vec![m("breite", "Real", "Breite."), m("höhe", "Real", "Höhe.")]),
        ),
        class("Quadrat", Some("Rechteck"), "Wie Rechteck.", vec![], vec![]),
        class(
            "Kreis",
            None,
            "Ein Kreis um einen Mittelpunkt.",
            with(shape_methods(), vec![m("mittelpunktSetzen", "mittelpunktSetzen(x, y)", "Setzt den Mittelpunkt.")]),
            with(shape_props(), vec![m("radius", "Real", "Radius.")]),
        ),
        class(
            "Ellipse",
            None,
            "Eine Ellipse mit zwei Radien.",
            with(shape_methods(), vec![m("mittelpunktSetzen", "mittelpunktSetzen(x, y)", "Setzt den Mittelpunkt.")]),
            with(shape_props(), vec![m("radiusx", "Real", "Waagerechter Radius."), m("radiusy", "Real", "Senkrechter Radius.")]),
        ),
        class(
            "Dreieck",
            None,
            "Ein Dreieck aus drei Punkten.",
            with(
                shape_methods(),
                vec![m("eckenSetzen", "eckenSetzen(x1, y1, x2, y2, x3, y3)", "Setzt die drei Eckpunkte.")],
            ),
            shape_props(),
        ),
        class(
            "Linie",
            None,
            "Eine Strecke zwischen zwei Punkten.",
            with(shape_methods(), vec![m("endPunkteSetzen", "endPunkteSetzen(x1, y1, x2, y2)", "Setzt Anfang und Ende.")]),
            vec![
                m("farbe", "Farbe", "Linienfarbe."),
                m("linienstärke", "Real", "Linienbreite."),
                m("linienart", "durchgezogen | gestrichelt | gepunktet", "Linienart."),
                m("sichtbar", "Boolean", "Ob die Linie gezeichnet wird."),
            ],
        ),
        class(
            "Textfeld",
            None,
            "Ein Feld mit einer oder mehreren Textzeilen.",
            with(shape_methods(), vec![m("zeileHinzufügen", "zeileHinzufügen(text)", "Hängt eine Zeile an.")]),
            vec![
                m("text", "String", "Gesamter Text."),
                m("schriftgröße", "Real", "Schriftgröße."),
                m("schriftfarbe", "Farbe", "Schriftfarbe."),
                m("ausrichtungHorizontal", "linksbündig | zentriert | rechtsbündig", "Waagerechte Ausrichtung."),
                m("ausrichtungVertikal", "obenbündig | mittig | untenbündig", "Senkrechte Ausrichtung."),
                m("durchsichtig", "Boolean", "Ohne Hintergrund."),
            ],
        ),
        class(
            "Turtle",
            None,
            "Eine Schildkröte, die beim Laufen zeichnet. Blickrichtung zu Beginn: nach rechts.",
            with(
                shape_methods(),
                vec![
                    m("vor", "vor(strecke)", "Läuft vorwärts."),
                    m("zurück", "zurück(strecke)", "Läuft rückwärts."),
                    m("linksDrehen", "linksDrehen(winkel)", "Dreht die Blickrichtung nach links."),
                    m("rechtsDrehen", "rechtsDrehen(winkel)", "Dreht die Blickrichtung nach rechts."),
                    m("links", "links(winkel)", "Kurzform von linksDrehen."),
                    m("rechts", "rechts(winkel)", "Kurzform von rechtsDrehen."),
                    m("stiftAuf", "stiftAuf()", "Hebt den Stift: nichts wird gezeichnet."),
                    m("stiftAb", "stiftAb()", "Senkt den Stift."),
                    m("zentrumSetzen", "zentrumSetzen(x, y)", "Springt ohne zu zeichnen."),
                ],
            ),
            vec![
                m("farbe", "Farbe", "Stiftfarbe."),
                m("linienstärke", "Real", "Stiftdicke."),
                m("füllart", "ausgemalt | durchsichtig", "Mit ausgemalt werden umlaufene Flächen gefüllt."),
                m("füllfarbe", "Farbe", "Füllfarbe."),
                m("turtleSichtbar", "Boolean", "Ob die Schildkröte selbst gezeichnet wird."),
            ],
        ),
        class(
            "Gruppe",
            None,
            "Fasst Objekte zusammen, die dann gemeinsam bewegt, gedreht und gestreckt werden.",
            with(
                shape_methods(),
                vec![
                    m("kopiere", "kopiere(objekt)", "Legt eine Kopie des Objekts in die Gruppe."),
                    m("schlucke", "schlucke(objekt)", "Nimmt das Original in die Gruppe auf."),
                ],
            ),
            vec![m("sichtbar", "Boolean", "Ob die Gruppe gezeichnet wird.")],
        ),
        class(
            "Grafik",
            None,
            "Platzhalter für ein Bild (der Prototyp zeigt nur einen Rahmen).",
            with(
                shape_methods(),
                vec![
                    m("ladeBild", "ladeBild(datei)", "Merkt sich den Dateinamen."),
                    m("bildEinpassen", "bildEinpassen()", "Noch ohne Wirkung."),
                ],
            ),
            vec![m("breite", "Real", "Breite."), m("höhe", "Real", "Höhe.")],
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_has_core_classes() {
        let c = catalog_2d();
        for n in ["Fenster", "Rechteck", "Kreis", "Turtle", "Gruppe"] {
            assert!(c.iter().any(|x| x.name == n), "{}", n);
        }
        assert!(c.iter().all(|x| !x.doc.is_empty()));
    }
}

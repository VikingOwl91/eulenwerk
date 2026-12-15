//! Deterministische Autovervollständigung aus Deklarationen, Schlüsselwörtern und Klassenkatalog.

use std::collections::HashMap;

use wb_core::{CatalogClass, CompletionItem};

use crate::lexer::norm;
use crate::Dialect;

const KEYWORDS_COMMON: &[(&str, &str)] = &[
    ("wenn", "wenn <Bedingung> dann ... *wenn"),
    ("dann", "Leitet den Rumpf einer wenn-Abfrage ein"),
    ("sonst", "Alternativzweig einer wenn-Abfrage"),
    ("wiederhole", "wiederhole <n> mal / immer / solange ... *wiederhole"),
    ("mal", "Zählschleife: wiederhole <n> mal"),
    ("immer", "Endlosschleife: wiederhole immer"),
    ("solange", "Kopfgesteuerte Schleife: wiederhole solange <Bedingung>"),
    ("fuer", "für <Objekt> ... *für"),
    ("methode", "Definiert eine Methode"),
    ("und", "Logisches UND"),
    ("oder", "Logisches ODER"),
    ("nicht", "Logisches NICHT"),
    ("wahr", "Wahrheitswert wahr"),
    ("falsch", "Wahrheitswert falsch"),
];

const BUILTINS: &[(&str, &str, &str)] = &[
    ("round", "round(zahl: Real): Integer", "Rundet auf die nächste Ganzzahl."),
    ("trunc", "trunc(zahl: Real): Integer", "Schneidet Nachkommastellen ab."),
    ("zufall", "zufall(von: Integer, bis: Integer): Integer", "Zufallszahl zwischen von und bis."),
    ("abs", "abs(zahl: Real): Real", "Betrag einer Zahl."),
    ("sqrt", "sqrt(zahl: Real): Real", "Quadratwurzel."),
    ("sin", "sin(winkel: Real): Real", "Sinus (Winkel in Grad)."),
    ("cos", "cos(winkel: Real): Real", "Cosinus (Winkel in Grad)."),
    ("tan", "tan(winkel: Real): Real", "Tangens (Winkel in Grad)."),
    ("arctan", "arctan(wert: Real): Real", "Arcustangens (Ergebnis in Grad)."),
];

const TYPES: &[(&str, &str)] = &[
    ("Integer", "Ganzzahl"),
    ("Real", "Gleitkommazahl"),
    ("String", "Zeichenkette"),
    ("Boolean", "Wahrheitswert (wahr/falsch)"),
];

const CONSTS: &[(&str, &str)] = &[
    ("schwarz", "Farbe #000000"),
    ("weiss", "Farbe #ffffff"),
    ("rot", "Farbe #e00000"),
    ("gruen", "Farbe #00a000"),
    ("blau", "Farbe #0000e0"),
    ("gelb", "Farbe #ffe000"),
    ("hellblau", "Farbe #8cc8ff"),
    ("hellgruen", "Farbe #90ee90"),
    ("grau", "Farbe #808080"),
    ("orange", "Farbe #ff8c00"),
    ("braun", "Farbe #8b4513"),
    ("ausgemalt", "Füllart: ausgefüllt"),
    ("durchsichtig", "Füllart: ohne Füllung"),
    ("schraffiert", "Füllart: schraffiert"),
    ("kariert", "Füllart: kariert"),
    ("durchgezogen", "Linienart: durchgezogen"),
    ("gestrichelt", "Linienart: gestrichelt"),
    ("gepunktet", "Linienart: gepunktet"),
    ("unsichtbar", "Linienart: unsichtbar"),
];

struct Symbols {
    /// norm(name) -> (Originalname, Typname)
    vars: HashMap<String, (String, String)>,
    /// norm(name) -> (Originalname, Signatur)
    methods: HashMap<String, (String, String)>,
}

/// Liest Deklarationen robust zeilenweise, damit auch unvollständiger Code beim Tippen klappt.
fn scan_symbols(src: &str, dialect: Dialect) -> Symbols {
    let mut vars = HashMap::new();
    let mut methods = HashMap::new();
    if dialect != Dialect::Eos1 {
        vars.insert("fenster".into(), ("fenster".into(), "Fenster".into()));
    }

    for raw_line in src.lines() {
        let line = raw_line.split("//").next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        let lower = norm(line);
        if lower.starts_with("methode ") || lower.starts_with("anweisung ") {
            let rest = line.split_once(char::is_whitespace).map(|x| x.1).unwrap_or("").trim();
            let name = rest.split(['(', ':', ' ']).next().unwrap_or("").trim();
            if !name.is_empty() && name.chars().all(|c| c.is_alphanumeric() || c == '_') {
                methods.insert(norm(name), (name.to_string(), rest.to_string()));
            }
            if let (Some(a), Some(b)) = (rest.find('('), rest.find(')')) {
                if a < b {
                    for part in rest[a + 1..b].split([';', ',']) {
                        let part = part.trim();
                        let part = if norm(part).starts_with("var ") {
                            part[3..].trim()
                        } else {
                            part
                        };
                        if let Some((lhs, rhs)) = part.split_once(':') {
                            let ty = rhs.trim();
                            for n in lhs.split(',') {
                                let n = n.trim();
                                if !n.is_empty() && n.chars().all(|c| c.is_alphanumeric() || c == '_') {
                                    vars.insert(norm(n), (n.to_string(), ty.to_string()));
                                }
                            }
                        }
                    }
                }
            }
            continue;
        }

        if !line.contains(":=") {
            if let Some((lhs, rhs)) = line.split_once(':') {
                let ty = rhs.split_whitespace().next().unwrap_or("").trim();
                if !ty.is_empty() && ty.chars().all(|c| c.is_alphanumeric() || c == '_') {
                    for n in lhs.split(',') {
                        let n = n.trim();
                        if !n.is_empty() && n.chars().all(|c| c.is_alphanumeric() || c == '_') {
                            vars.insert(norm(n), (n.to_string(), ty.to_string()));
                        }
                    }
                }
            }
        }
    }
    Symbols { vars, methods }
}

fn prefix_up_to(src: &str, line: usize, col: usize) -> &str {
    let target_line = src.lines().nth(line.saturating_sub(1)).unwrap_or("");
    let byte_end = target_line
        .char_indices()
        .nth(col.saturating_sub(1))
        .map(|(i, _)| i)
        .unwrap_or(target_line.len());
    &target_line[..byte_end]
}

fn is_ident(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

fn tail_word(s: &str) -> (&str, &str) {
    let idx = s
        .char_indices()
        .rev()
        .find(|(_, c)| !is_ident(*c))
        .map(|(i, c)| i + c.len_utf8())
        .unwrap_or(0);
    (&s[..idx], &s[idx..])
}

fn collect_class_members(class_name: &str, catalog: &[CatalogClass], out: &mut Vec<CompletionItem>, prefix: &str) {
    let key = norm(class_name);
    let Some(cls) = catalog.iter().find(|c| norm(&c.name) == key) else {
        return;
    };
    if let Some(parent) = &cls.parent {
        collect_class_members(parent, catalog, out, prefix);
    }
    let p_norm = norm(prefix);
    for m in &cls.methods {
        if norm(&m.name).starts_with(&p_norm) {
            let needs_args = m.signature.contains('(') && !m.signature.ends_with("()");
            out.push(CompletionItem {
                label: m.name.clone(),
                insert_text: if needs_args { format!("{}(", m.name) } else { format!("{}()", m.name) },
                kind: "method".into(),
                detail: m.signature.clone(),
                doc: m.doc.clone(),
            });
        }
    }
    for prop in &cls.properties {
        if norm(&prop.name).starts_with(&p_norm) {
            out.push(CompletionItem {
                label: prop.name.clone(),
                insert_text: prop.name.clone(),
                kind: "property".into(),
                detail: prop.signature.clone(),
                doc: prop.doc.clone(),
            });
        }
    }
}

pub fn complete(src: &str, dialect: Dialect, catalog: &[CatalogClass], line: usize, col: usize) -> Vec<CompletionItem> {
    let before = prefix_up_to(src, line, col);
    let syms = scan_symbols(src, dialect);
    let (head, word) = tail_word(before);

    // 1. Member-Zugriff nach `<obj>.`
    if let Some(before_dot) = head.strip_suffix('.') {
        let (_, target) = tail_word(before_dot);
        if !target.is_empty() {
            if let Some((_, ty)) = syms.vars.get(&norm(target)) {
                let mut items = Vec::new();
                collect_class_members(ty, catalog, &mut items, word);
                items.sort_by(|a, b| a.label.cmp(&b.label));
                items.dedup_by(|a, b| a.label == b.label && a.kind == b.kind);
                return items;
            }
        }
        return Vec::new();
    }

    let p_norm = norm(word);
    let mut items = Vec::new();

    // 2. Typannotation nach `:` (nicht `:=`)
    let trimmed_head = head.trim_end();
    if trimmed_head.ends_with(':') && !trimmed_head.ends_with(":=") {
        for (ty, doc) in TYPES {
            if norm(ty).starts_with(&p_norm) {
                items.push(CompletionItem {
                    label: (*ty).into(),
                    insert_text: (*ty).into(),
                    kind: "class".into(),
                    detail: "Basistyp".into(),
                    doc: (*doc).into(),
                });
            }
        }
        for c in catalog {
            if norm(&c.name).starts_with(&p_norm) {
                items.push(CompletionItem {
                    label: c.name.clone(),
                    insert_text: c.name.clone(),
                    kind: "class".into(),
                    detail: "Klasse".into(),
                    doc: c.doc.clone(),
                });
            }
        }
        return items;
    }

    // 3. Freier Kontext: Variablen, eigene Methoden, Schlüsselwörter, Funktionen, Konstanten
    for (orig, ty) in syms.vars.values() {
        if norm(orig).starts_with(&p_norm) {
            items.push(CompletionItem {
                label: orig.clone(),
                insert_text: orig.clone(),
                kind: "var".into(),
                detail: ty.clone(),
                doc: format!("Deklarierte Variable ({})", ty),
            });
        }
    }
    for (orig, sig) in syms.methods.values() {
        if norm(orig).starts_with(&p_norm) {
            items.push(CompletionItem {
                label: orig.clone(),
                insert_text: format!("{}(", orig),
                kind: "method".into(),
                detail: sig.clone(),
                doc: "Eigene Methode".into(),
            });
        }
    }
    for (kw, doc) in KEYWORDS_COMMON {
        if kw.starts_with(&p_norm) {
            items.push(CompletionItem {
                label: (*kw).into(),
                insert_text: (*kw).into(),
                kind: "keyword".into(),
                detail: "Schlüsselwort".into(),
                doc: (*doc).into(),
            });
        }
    }
    if dialect == Dialect::Eos1 {
        if "ende".starts_with(&p_norm) {
            items.push(CompletionItem {
                label: "ende".into(),
                insert_text: "ende".into(),
                kind: "keyword".into(),
                detail: "Schlüsselwort".into(),
                doc: "Beendet eine Methode in EOS 1".into(),
            });
        }
    } else if "ergebnis".starts_with(&p_norm) {
        items.push(CompletionItem {
            label: "ergebnis".into(),
            insert_text: "ergebnis".into(),
            kind: "keyword".into(),
            detail: "Rückgabewert".into(),
            doc: "Setzt den Rückgabewert einer Methode".into(),
        });
    }
    for (name, sig, doc) in BUILTINS {
        if name.starts_with(&p_norm) {
            items.push(CompletionItem {
                label: (*name).into(),
                insert_text: format!("{}(", name),
                kind: "function".into(),
                detail: (*sig).into(),
                doc: (*doc).into(),
            });
        }
    }
    for (c, doc) in CONSTS {
        if c.starts_with(&p_norm) {
            items.push(CompletionItem {
                label: (*c).into(),
                insert_text: (*c).into(),
                kind: "const".into(),
                detail: "Konstante".into(),
                doc: (*doc).into(),
            });
        }
    }

    items.sort_by(|a, b| a.label.cmp(&b.label));
    items.truncate(40);
    items
}

#[cfg(test)]
mod tests {
    use super::*;
    use wb_core::CatalogMember;

    fn sample_catalog() -> Vec<CatalogClass> {
        vec![CatalogClass {
            name: "Kreis".into(),
            parent: None,
            doc: "Ein Kreis".into(),
            methods: vec![CatalogMember {
                name: "verschieben".into(),
                signature: "verschieben(dx, dy)".into(),
                doc: "Verschiebt".into(),
            }],
            properties: vec![CatalogMember {
                name: "radius".into(),
                signature: "Real".into(),
                doc: "Radius".into(),
            }],
        }]
    }

    #[test]
    fn completes_members_after_dot() {
        let cat = sample_catalog();
        let items = complete("k:Kreis\nk.", Dialect::Eos2, &cat, 2, 3);
        assert!(items.iter().any(|i| i.label == "verschieben" && i.kind == "method"));
        assert!(items.iter().any(|i| i.label == "radius" && i.kind == "property"));
    }

    #[test]
    fn completes_types_after_colon() {
        let cat = sample_catalog();
        let items = complete("k: Kr", Dialect::Eos2, &cat, 1, 6);
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].label, "Kreis");
    }

    #[test]
    fn completes_keywords_and_vars() {
        let cat = sample_catalog();
        let items = complete("kreis1:Kreis\nkr", Dialect::Eos2, &cat, 2, 3);
        assert!(items.iter().any(|i| i.label == "kreis1" && i.kind == "var"));
    }
}

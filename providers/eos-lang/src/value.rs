//! Laufzeitwerte und Farben.

use crate::lexer::norm;

#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Int(i64),
    Real(f64),
    Bool(bool),
    Str(String),
    Color(String),
    /// Aufzählungskonstante wie `ausgemalt` (normalisiert).
    Enum(String),
    Obj(usize),
    Void,
}

impl Value {
    pub fn type_name(&self) -> &'static str {
        match self {
            Value::Int(_) => "Integer",
            Value::Real(_) => "Real",
            Value::Bool(_) => "Boolean",
            Value::Str(_) => "String",
            Value::Color(_) => "Farbe",
            Value::Enum(_) => "Konstante",
            Value::Obj(_) => "Objekt",
            Value::Void => "nichts",
        }
    }

    pub fn as_f64(&self) -> Result<f64, String> {
        match self {
            Value::Int(i) => Ok(*i as f64),
            Value::Real(r) => Ok(*r),
            other => Err(format!("Zahl erwartet, aber {} bekommen", other.type_name())),
        }
    }

    pub fn as_bool(&self) -> Result<bool, String> {
        match self {
            Value::Bool(b) => Ok(*b),
            other => Err(format!("Wahrheitswert erwartet, aber {} bekommen", other.type_name())),
        }
    }

    pub fn display(&self) -> String {
        match self {
            Value::Int(i) => i.to_string(),
            Value::Real(r) => fmt_real(*r),
            Value::Bool(true) => "wahr".to_string(),
            Value::Bool(false) => "falsch".to_string(),
            Value::Str(s) => s.clone(),
            Value::Color(c) => c.clone(),
            Value::Enum(e) => e.clone(),
            Value::Obj(id) => format!("<Objekt {}>", id),
            Value::Void => String::new(),
        }
    }
}

pub fn fmt_real(r: f64) -> String {
    if !r.is_finite() {
        return "?".to_string();
    }
    if r == r.trunc() && r.abs() < 1e15 {
        return format!("{}", r as i64);
    }
    let s = format!("{:.4}", r);
    s.trim_end_matches('0').trim_end_matches('.').to_string()
}

const NAMED: [(&str, &str); 24] = [
    ("schwarz", "#000000"),
    ("weiss", "#ffffff"),
    ("rot", "#e00000"),
    ("gruen", "#00a000"),
    ("blau", "#0000e0"),
    ("gelb", "#ffe000"),
    ("hellgruen", "#90ee90"),
    ("hellblau", "#8cc8ff"),
    ("hellgrau", "#d3d3d3"),
    ("dunkelgrau", "#505050"),
    ("grau", "#808080"),
    ("braun", "#8b4513"),
    ("orange", "#ff8c00"),
    ("lila", "#800080"),
    ("rosa", "#ffb6c1"),
    ("magenta", "#ff00ff"),
    ("cyan", "#00e0e0"),
    ("tuerkis", "#30d5c8"),
    ("dunkelblau", "#00008b"),
    ("dunkelgruen", "#006400"),
    ("dunkelrot", "#8b0000"),
    ("silber", "#c0c0c0"),
    ("gold", "#ffd700"),
    ("hellgelb", "#ffffb0"),
];

/// Farbname (normalisiert) zu `#rrggbb`.
pub fn named_color(n: &str) -> Option<&'static str> {
    NAMED.iter().find(|(k, _)| *k == n).map(|(_, v)| *v)
}

/// Farbe aus Name oder Hexcode.
pub fn parse_color(s: &str) -> Option<String> {
    let t = s.trim();
    if let Some(hex) = t.strip_prefix('#') {
        if (hex.len() == 6 || hex.len() == 8) && hex.chars().all(|c| c.is_ascii_hexdigit()) {
            return Some(format!("#{}", hex.to_lowercase()));
        }
        return None;
    }
    named_color(&norm(t)).map(|c| c.to_string())
}

/// Aufzählungskonstanten, die als Wert gelten.
pub fn is_enum_const(n: &str) -> bool {
    matches!(
        n,
        "ausgemalt"
            | "durchsichtig"
            | "schraffiert"
            | "kariert"
            | "durchgezogen"
            | "gestrichelt"
            | "gepunktet"
            | "unsichtbar"
            | "linksbuendig"
            | "rechtsbuendig"
            | "zentriert"
            | "mittig"
            | "obenbuendig"
            | "untenbuendig"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colors() {
        assert_eq!(named_color("weiss"), Some("#ffffff"));
        assert_eq!(parse_color("Hellgrün").as_deref(), Some("#90ee90"));
        assert_eq!(parse_color("#ABCDEF").as_deref(), Some("#abcdef"));
        assert!(parse_color("#12").is_none());
        assert!(parse_color("rot").is_some());
    }

    #[test]
    fn display_reals() {
        assert_eq!(Value::Real(2.0).display(), "2");
        assert_eq!(Value::Real(2.5).display(), "2.5");
        assert_eq!(Value::Bool(true).display(), "wahr");
    }
}

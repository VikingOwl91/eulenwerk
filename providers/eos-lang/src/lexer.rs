//! Lexer für EOS. Bezeichner und Schlüsselwörter sind unabhängig von Groß-/Kleinschreibung
//! und von Umlauten (`ü` = `ue`).

use wb_core::Diagnostic;

/// Normalisiert für Vergleiche: klein, `ä->ae ö->oe ü->ue ß->ss`.
pub fn norm(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            'ä' | 'Ä' => out.push_str("ae"),
            'ö' | 'Ö' => out.push_str("oe"),
            'ü' | 'Ü' => out.push_str("ue"),
            'ß' => out.push_str("ss"),
            c => out.extend(c.to_lowercase()),
        }
    }
    out
}

#[derive(Clone, Debug, PartialEq)]
pub enum Tok {
    Word(String),
    Int(i64),
    Real(f64),
    Str(String),
    Color(String),
    Op(&'static str),
    /// Block-Ende wie `*wenn`; enthält das normalisierte Schlüsselwort.
    End(&'static str),
    Eof,
}

#[derive(Clone, Debug)]
pub struct Token {
    pub tok: Tok,
    pub line: usize,
    pub col: usize,
}

const END_WORDS: [&str; 6] = ["wenn", "wiederhole", "fuer", "methode", "anweisung", "programm"];

fn is_ident_start(c: char) -> bool {
    c.is_alphabetic() || c == '_'
}

fn is_ident_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

pub fn lex(src: &str) -> Result<Vec<Token>, Diagnostic> {
    let chars: Vec<char> = src.chars().collect();
    let mut toks = Vec::new();
    let mut i = 0;
    let mut line = 1;
    let mut col = 1;

    macro_rules! adv {
        () => {{
            if chars[i] == '\n' {
                line += 1;
                col = 1;
            } else {
                col += 1;
            }
            i += 1;
        }};
    }

    while i < chars.len() {
        let c = chars[i];
        if c.is_whitespace() {
            adv!();
            continue;
        }
        if c == '/' && i + 1 < chars.len() && chars[i + 1] == '/' {
            while i < chars.len() && chars[i] != '\n' {
                adv!();
            }
            continue;
        }
        let (tl, tc) = (line, col);
        if is_ident_start(c) {
            let start = i;
            while i < chars.len() && is_ident_char(chars[i]) {
                adv!();
            }
            let w: String = chars[start..i].iter().collect();
            toks.push(Token { tok: Tok::Word(w), line: tl, col: tc });
            continue;
        }
        if c.is_ascii_digit() {
            let start = i;
            while i < chars.len() && chars[i].is_ascii_digit() {
                adv!();
            }
            let mut is_real = false;
            if i + 1 < chars.len() && chars[i] == '.' && chars[i + 1].is_ascii_digit() {
                is_real = true;
                adv!();
                while i < chars.len() && chars[i].is_ascii_digit() {
                    adv!();
                }
            }
            let text: String = chars[start..i].iter().collect();
            let tok = if is_real {
                Tok::Real(text.parse().map_err(|_| Diagnostic::error(tl, tc, "Ungültige Zahl"))?)
            } else {
                match text.parse::<i64>() {
                    Ok(v) => Tok::Int(v),
                    Err(_) => return Err(Diagnostic::error(tl, tc, "Zahl ist zu groß")),
                }
            };
            toks.push(Token { tok, line: tl, col: tc });
            continue;
        }
        if c == '\'' || c == '"' {
            let quote = c;
            adv!();
            let mut s = String::new();
            loop {
                if i >= chars.len() || chars[i] == '\n' {
                    return Err(Diagnostic::error(tl, tc, "Zeichenkette nicht abgeschlossen"));
                }
                if chars[i] == quote {
                    if i + 1 < chars.len() && chars[i + 1] == quote {
                        s.push(quote);
                        adv!();
                        adv!();
                        continue;
                    }
                    adv!();
                    break;
                }
                s.push(chars[i]);
                adv!();
            }
            toks.push(Token { tok: Tok::Str(s), line: tl, col: tc });
            continue;
        }
        if c == '#' {
            let start = i;
            adv!();
            while i < chars.len() && chars[i].is_ascii_hexdigit() {
                adv!();
            }
            let hex: String = chars[start + 1..i].iter().collect();
            if hex.len() != 6 && hex.len() != 8 {
                return Err(Diagnostic::error(tl, tc, "Farbcode muss #RRGGBB oder #RRGGBBAA sein"));
            }
            toks.push(Token { tok: Tok::Color(format!("#{}", hex.to_lowercase())), line: tl, col: tc });
            continue;
        }
        if c == '*' {
            let mut j = i + 1;
            while j < chars.len() && is_ident_char(chars[j]) {
                j += 1;
            }
            let word: String = chars[i + 1..j].iter().collect();
            let n = norm(&word);
            if let Some(kw) = END_WORDS.iter().find(|k| **k == n) {
                while i < j {
                    adv!();
                }
                toks.push(Token { tok: Tok::End(kw), line: tl, col: tc });
                continue;
            }
        }
        let two: String = chars[i..(i + 2).min(chars.len())].iter().collect();
        let op2: Option<&'static str> = match two.as_str() {
            ":=" => Some(":="),
            "<>" => Some("<>"),
            "<=" => Some("<="),
            ">=" => Some(">="),
            _ => None,
        };
        if let Some(op) = op2 {
            adv!();
            adv!();
            toks.push(Token { tok: Tok::Op(op), line: tl, col: tc });
            continue;
        }
        let op1: Option<&'static str> = match c {
            '=' => Some("="),
            '<' => Some("<"),
            '>' => Some(">"),
            '+' => Some("+"),
            '-' => Some("-"),
            '*' => Some("*"),
            '/' => Some("/"),
            '(' => Some("("),
            ')' => Some(")"),
            ',' => Some(","),
            ';' => Some(";"),
            ':' => Some(":"),
            '.' => Some("."),
            _ => None,
        };
        match op1 {
            Some(op) => {
                adv!();
                toks.push(Token { tok: Tok::Op(op), line: tl, col: tc });
            }
            None => {
                return Err(Diagnostic::error(tl, tc, format!("Unerwartetes Zeichen '{}'", c)));
            }
        }
    }
    toks.push(Token { tok: Tok::Eof, line, col });
    Ok(toks)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(src: &str) -> Vec<Tok> {
        lex(src).unwrap().into_iter().map(|t| t.tok).collect()
    }

    #[test]
    fn normalizes_umlauts() {
        assert_eq!(norm("Füllfarbe"), "fuellfarbe");
        assert_eq!(norm("WEISS"), "weiss");
        assert_eq!(norm("weiß"), "weiss");
        assert_eq!(norm("Linienstärke"), "linienstaerke");
    }

    #[test]
    fn lexes_assignment_and_comment() {
        let k = kinds("x := 3.5 // hallo\n*wiederhole");
        assert_eq!(k[0], Tok::Word("x".into()));
        assert_eq!(k[1], Tok::Op(":="));
        assert_eq!(k[2], Tok::Real(3.5));
        assert_eq!(k[3], Tok::End("wiederhole"));
        assert_eq!(k[4], Tok::Eof);
    }

    #[test]
    fn lexes_end_with_umlaut_and_ascii() {
        assert_eq!(kinds("*für")[0], Tok::End("fuer"));
        assert_eq!(kinds("*FUER")[0], Tok::End("fuer"));
        assert_eq!(kinds("a*b")[1], Tok::Op("*"));
    }

    #[test]
    fn lexes_colors_and_strings() {
        assert_eq!(kinds("#FF00aa")[0], Tok::Color("#ff00aa".into()));
        assert_eq!(kinds("'a''b'")[0], Tok::Str("a'b".into()));
        assert!(lex("#12").is_err());
        assert!(lex("'offen").is_err());
    }

    #[test]
    fn tracks_lines() {
        let t = lex("a\r\r\nb").unwrap();
        assert_eq!(t[1].line, 2);
    }
}

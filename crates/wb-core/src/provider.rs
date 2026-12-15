//! Provider-Schnittstelle für Eulenwerk: völlig unabhängig von einer konkreten Sprache.

use crate::json::{arr, esc, ObjWriter};
use crate::scene::{Diagnostic, ObjectSnapshot, Scene2D};

#[derive(Clone, Debug, PartialEq)]
pub struct ProviderInfo {
    pub id: String,
    pub name: String,
    pub version: String,
    pub description: String,
    pub extensions: Vec<String>,
    pub world_kind: String,
}

impl ProviderInfo {
    pub fn to_json(&self) -> String {
        let mut o = ObjWriter::new();
        o.str("id", &self.id)
            .str("name", &self.name)
            .str("version", &self.version)
            .str("description", &self.description)
            .raw("extensions", &arr(self.extensions.iter().map(|e| esc(e))))
            .str("worldKind", &self.world_kind);
        o.finish()
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct CatalogMember {
    pub name: String,
    pub signature: String,
    pub doc: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct CatalogClass {
    pub name: String,
    pub parent: Option<String>,
    pub doc: String,
    pub methods: Vec<CatalogMember>,
    pub properties: Vec<CatalogMember>,
}

fn member_json(m: &CatalogMember) -> String {
    let mut o = ObjWriter::new();
    o.str("name", &m.name).str("signature", &m.signature).str("doc", &m.doc);
    o.finish()
}

impl CatalogClass {
    pub fn to_json(&self) -> String {
        let mut o = ObjWriter::new();
        o.str("name", &self.name);
        match &self.parent {
            Some(p) => o.str("parent", p),
            None => o.raw("parent", "null"),
        };
        o.str("doc", &self.doc)
            .raw("methods", &arr(self.methods.iter().map(member_json)))
            .raw("properties", &arr(self.properties.iter().map(member_json)));
        o.finish()
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct DocExample {
    pub title: String,
    pub code: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DocSection {
    pub title: String,
    pub body: String,
    pub examples: Vec<DocExample>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct LanguageDoc {
    pub title: String,
    pub summary: String,
    pub sections: Vec<DocSection>,
}

impl LanguageDoc {
    pub fn to_json(&self) -> String {
        let secs = arr(self.sections.iter().map(|s| {
            let exs = arr(s.examples.iter().map(|e| {
                let mut eo = ObjWriter::new();
                eo.str("title", &e.title).str("code", &e.code);
                eo.finish()
            }));
            let mut so = ObjWriter::new();
            so.str("title", &s.title).str("body", &s.body).raw("examples", &exs);
            so.finish()
        }));
        let mut o = ObjWriter::new();
        o.str("title", &self.title).str("summary", &self.summary).raw("sections", &secs);
        o.finish()
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct CompletionItem {
    pub label: String,
    pub insert_text: String,
    /// `keyword | class | method | property | var | function | const`
    pub kind: String,
    pub detail: String,
    pub doc: String,
}

impl CompletionItem {
    pub fn to_json(&self) -> String {
        let mut o = ObjWriter::new();
        o.str("label", &self.label)
            .str("insertText", &self.insert_text)
            .str("kind", &self.kind)
            .str("detail", &self.detail)
            .str("doc", &self.doc);
        o.finish()
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum StepStatus {
    Ready,
    Running,
    Finished,
    Error(String),
}

impl StepStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            StepStatus::Ready => "ready",
            StepStatus::Running => "running",
            StepStatus::Finished => "finished",
            StepStatus::Error(_) => "error",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SessionState {
    pub provider_id: String,
    pub status: StepStatus,
    pub current_line: Option<usize>,
    pub steps_executed: u64,
    pub diagnostics: Vec<Diagnostic>,
    pub objects: Vec<ObjectSnapshot>,
    pub scene: Scene2D,
    pub output: Vec<String>,
}

impl SessionState {
    pub fn to_json(&self) -> String {
        let mut o = ObjWriter::new();
        o.str("provider", &self.provider_id).str("status", self.status.as_str());
        if let StepStatus::Error(m) = &self.status {
            o.str("error", m);
        }
        match self.current_line {
            Some(l) => o.int("line", l as i64),
            None => o.raw("line", "null"),
        };
        o.int("steps", self.steps_executed as i64)
            .raw("diagnostics", &arr(self.diagnostics.iter().map(|d| d.to_json())))
            .raw("objects", &arr(self.objects.iter().map(|x| x.to_json())))
            .raw("scene", &self.scene.to_json())
            .raw("output", &arr(self.output.iter().map(|s| esc(s))));
        o.finish()
    }
}

/// Eine laufende Programmausführung.
pub trait RuntimeSession {
    fn step(&mut self, max_steps: usize) -> SessionState;
    fn state(&self) -> SessionState;
}

/// Eine Sprache samt Laufzeit, Katalog, Dokumentation und Vervollständigung.
pub trait LanguageProvider {
    fn info(&self) -> ProviderInfo;
    fn catalog(&self) -> Vec<CatalogClass>;
    fn docs(&self) -> LanguageDoc;
    fn parse_diagnostics(&self, source: &str) -> Vec<Diagnostic>;
    /// Deterministische Vorschläge an 1-basierter Zeile und Spalte.
    fn complete(&self, source: &str, line: usize, col: usize) -> Vec<CompletionItem>;
    fn create_session(&self, source: &str) -> Box<dyn RuntimeSession>;
}

const CP1252_HIGH: [char; 32] = [
    '\u{20AC}', '\u{81}', '\u{201A}', '\u{0192}', '\u{201E}', '\u{2026}', '\u{2020}', '\u{2021}',
    '\u{02C6}', '\u{2030}', '\u{0160}', '\u{2039}', '\u{0152}', '\u{8D}', '\u{017D}', '\u{8F}',
    '\u{90}', '\u{2018}', '\u{2019}', '\u{201C}', '\u{201D}', '\u{2022}', '\u{2013}', '\u{2014}',
    '\u{02DC}', '\u{2122}', '\u{0161}', '\u{203A}', '\u{0153}', '\u{9D}', '\u{017E}', '\u{0178}',
];

/// Dekodiert Quelltext: zuerst UTF-8, sonst Windows-1252.
pub fn decode_source_bytes(bytes: &[u8]) -> String {
    let bytes = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(bytes);
    match std::str::from_utf8(bytes) {
        Ok(s) => s.to_string(),
        Err(_) => bytes
            .iter()
            .map(|&b| match b {
                0x80..=0x9F => CP1252_HIGH[(b - 0x80) as usize],
                _ => b as char,
            })
            .collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_utf8_and_cp1252() {
        assert_eq!(decode_source_bytes("Füllfarbe".as_bytes()), "Füllfarbe");
        let bytes = [b'F', 0xFC, b'l', b'l', b'f', b'a', b'r', b'b', b'e', b' ', 0x80];
        assert_eq!(decode_source_bytes(&bytes), "Füllfarbe €");
        assert_eq!(decode_source_bytes(&[0xEF, 0xBB, 0xBF, b'a']), "a");
    }

    #[test]
    fn completion_and_doc_json() {
        let c = CompletionItem {
            label: "verschieben".into(),
            insert_text: "verschieben(".into(),
            kind: "method".into(),
            detail: "verschieben(dx, dy)".into(),
            doc: "Verschiebt".into(),
        };
        assert!(c.to_json().contains("\"insertText\":\"verschieben(\""));

        let d = LanguageDoc {
            title: "Test".into(),
            summary: "Kurz".into(),
            sections: vec![DocSection {
                title: "S1".into(),
                body: "Text".into(),
                examples: vec![DocExample { title: "B1".into(), code: "x := 1".into() }],
            }],
        };
        assert!(d.to_json().contains("\"sections\":[{"));
    }
}

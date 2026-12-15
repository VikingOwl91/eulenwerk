//! EOS-Provider (`eos1`, `eos2`, `eos3`) für Eulenwerk.

mod catalog;
mod docs;

use eos_lang::{check, complete, Dialect, Eos2dSession};
use wb_core::{CatalogClass, CompletionItem, Diagnostic, LanguageDoc, LanguageProvider, ProviderInfo, RuntimeSession};

pub struct EosProvider {
    dialect: Dialect,
}

impl EosProvider {
    pub fn new(dialect: Dialect) -> Self {
        EosProvider { dialect }
    }
}

impl LanguageProvider for EosProvider {
    fn info(&self) -> ProviderInfo {
        let (name, description) = match self.dialect {
            Dialect::Eos1 => ("EOS 1", "Klassischer Dialekt: Methoden enden mit 'ende', Parameter mit ';' getrennt."),
            Dialect::Eos2 => ("EOS 2", "Dialekt von EOS 2: '*methode', Parameter mit ',', Hex-Farben, ergebnis."),
            Dialect::Eos3 => ("EOS 3", "Tolerante Obermenge von EOS 1 und EOS 2."),
        };
        ProviderInfo {
            id: self.dialect.id().to_string(),
            name: name.to_string(),
            version: env!("CARGO_PKG_VERSION").to_string(),
            description: description.to_string(),
            extensions: vec!["eos".to_string()],
            world_kind: "2d".to_string(),
        }
    }

    fn catalog(&self) -> Vec<CatalogClass> {
        catalog::catalog_2d()
    }

    fn docs(&self) -> LanguageDoc {
        docs::docs_for(self.dialect)
    }

    fn parse_diagnostics(&self, source: &str) -> Vec<Diagnostic> {
        check(source, self.dialect)
    }

    fn complete(&self, source: &str, line: usize, col: usize) -> Vec<CompletionItem> {
        let cat = catalog::catalog_2d();
        complete(source, self.dialect, &cat, line, col)
    }

    fn create_session(&self, source: &str) -> Box<dyn RuntimeSession> {
        Box::new(Eos2dSession::new(self.dialect.id(), self.dialect, source))
    }
}

pub fn providers() -> Vec<Box<dyn LanguageProvider>> {
    vec![
        Box::new(EosProvider::new(Dialect::Eos1)),
        Box::new(EosProvider::new(Dialect::Eos2)),
        Box::new(EosProvider::new(Dialect::Eos3)),
    ]
}

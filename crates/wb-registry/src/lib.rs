//! Zentrale Registry aller Sprach-Provider in Eulenwerk.

use wb_core::{LanguageProvider, ProviderInfo};

pub struct ProviderRegistry {
    providers: Vec<Box<dyn LanguageProvider>>,
}

impl ProviderRegistry {
    pub fn list(&self) -> Vec<ProviderInfo> {
        self.providers.iter().map(|p| p.info()).collect()
    }

    pub fn get(&self, id: &str) -> Option<&dyn LanguageProvider> {
        self.providers.iter().find(|p| p.info().id == id).map(|p| p.as_ref())
    }
}

pub fn default_registry() -> ProviderRegistry {
    let mut providers: Vec<Box<dyn LanguageProvider>> = Vec::new();
    providers.extend(eos_provider::providers());
    ProviderRegistry { providers }
}

#[cfg(test)]
mod tests {
    use super::*;
    use wb_core::StepStatus;

    #[test]
    fn registry_lists_three_eos_providers() {
        let r = default_registry();
        let ids: Vec<_> = r.list().into_iter().map(|i| i.id).collect();
        assert_eq!(ids, ["eos1", "eos2", "eos3"]);
        assert!(r.get("eos2").is_some());
        assert!(r.get("nope").is_none());
    }

    #[test]
    fn provider_end_to_end() {
        let r = default_registry();
        let p = r.get("eos2").unwrap();
        let mut s = p.create_session("k:Kreis\nk.radius := 7\nk.verschieben(1,1)");
        let st = s.step(100);
        assert_eq!(st.status, StepStatus::Finished);
        assert_eq!(st.scene.nodes.len(), 1);
        assert!(!p.catalog().is_empty());
        assert!(!p.docs().sections.is_empty());
        assert!(!p.complete("k:Kreis\nk.", 2, 3).is_empty());
        assert!(p.parse_diagnostics("wenn").iter().any(|d| d.is_error()));
    }
}

//! Generische Workbench-Schnittstelle: Sprache plus Laufzeit hinter einem schmalen Trait.

pub mod json;
pub mod provider;
pub mod scene;

pub use provider::*;
pub use scene::*;

//! Sprachkern von EOS: Lexer, Parser, 2D-Welt, Vervollständigung und schrittweise VM.

pub mod ast;
pub mod complete;
pub mod lexer;
pub mod parser;
pub mod value;
pub mod vm;
pub mod world2d;

pub use complete::complete;
pub use vm::{check, Eos2dSession};

/// Sprachvariante. Sie bestimmt Warnungen und Geometrie-Details (Drehpunkt).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dialect {
    Eos1,
    Eos2,
    Eos3,
}

impl Dialect {
    pub fn id(&self) -> &'static str {
        match self {
            Dialect::Eos1 => "eos1",
            Dialect::Eos2 => "eos2",
            Dialect::Eos3 => "eos3",
        }
    }

    pub fn from_id(id: &str) -> Option<Dialect> {
        match id {
            "eos1" => Some(Dialect::Eos1),
            "eos2" => Some(Dialect::Eos2),
            "eos3" => Some(Dialect::Eos3),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests;

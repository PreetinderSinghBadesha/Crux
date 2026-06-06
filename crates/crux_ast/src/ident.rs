use crate::{Span, Spanned};

// Identifiers in Crux are simple strings with an associated span for error reporting and tooling
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Ident {
    pub name: String,
    pub span: Span,
}

impl Spanned for Ident {
    fn span(&self) -> Span {
        self.span
    }
}
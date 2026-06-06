#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
// start and end are byte offsets in the source code for this AST node
// helps with error reporting and tooling
pub struct Span {
    pub start: usize,
    pub end: usize,
}

// helper trait for AST nodes that have a span
impl Span {
    pub fn new(start: usize, end: usize) -> Self {
        Self { start, end }
    }
}

// trait for AST nodes that have a span
// this allows us to get the span of any AST node that implements Spanned
pub trait Spanned {
    fn span(&self) -> Span;
}
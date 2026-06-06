use crate::*;

#[derive(Debug, Clone, PartialEq)]
pub struct TypeDecl {
    pub name: Ident,
    pub fields: Vec<FieldDecl>,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FieldDecl {
    pub name: Ident,
    pub type_ref: TypeRef,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq)]
pub enum TypeRef {
    Primitive {
        kind: PrimitiveType,
        span: Span,
    },
    Named {
        name: Ident,
    },
    List {
        inner: Box<TypeRef>,
        span: Span,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PrimitiveType {
    String,
    Number,
    Bool,
    Markdown,
    Json,
    File,
}

impl Spanned for TypeDecl {
    fn span(&self) -> Span {
        self.span
    }
}

impl Spanned for FieldDecl {
    fn span(&self) -> Span {
        self.span
    }
}

impl Spanned for TypeRef {
    fn span(&self) -> Span {
        match self {
            TypeRef::Primitive { span, .. } => *span,
            TypeRef::Named { name } => name.span(),
            TypeRef::List { span, .. } => *span,
        }
    }
}
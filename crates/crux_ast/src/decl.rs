use crate::*;

#[derive(Debug, Clone, PartialEq)]
pub struct Program {
    pub items: Vec<Item>,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Item {
    Type(TypeDecl),
    Tool(ToolDecl),
    Store(StoreDecl),
    Agent(AgentDecl),
    Workflow(WorkflowDecl),
}

impl Spanned for Program {
    fn span(&self) -> Span {
        self.span
    }
}

impl Spanned for Item {
    fn span(&self) -> Span {
        match self {
            Item::Type(node) => node.span(),
            Item::Tool(node) => node.span(),
            Item::Store(node) => node.span(),
            Item::Agent(node) => node.span(),
            Item::Workflow(node) => node.span(),
        }
    }
}
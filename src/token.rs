use crate::span::Span;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TokenKind {
    // Keywords
    Fn,
    Return,

    // Primitive Types
    U8,
    U16,
    U32,
    U64,
    Usize,
    I8,
    I16,
    I32,
    I64,
    Isize,

    IntLit { value: u64, suffix: Option<String> },
    Ident(String),

    // Ops & Sym
    Plus,      // +
    Minus,     // -
    EqEq,      // ==
    NotEq,     // !=
    Arrow,     // ->
    SemiColon, //;

    // Delimiters
    LParen, // (
    RParen, // )
    LBrace, // {
    RBrace, // }

    // Control
    Eof,
    Err
}

#[derive(Debug, Clone)]
pub struct Token {
    pub kind: TokenKind,
    pub span: Span,
}

impl Token {
    pub fn new(kind: TokenKind, span: Span) -> Token {
        Token { kind, span }
    }

    pub fn eq(&self, other: &Token) -> bool {
        self.kind == other.kind
    }
}

use std::fmt::Display;

#[derive(Debug, Clone, PartialEq)]
pub enum TokenKind {
    // special
    Null,
    Ident(String),
    Number(i32),

    // operators
    Plus,
    Minus,
    Mult,
    Slash,
    Equal,
    NotEqual,
    Less,
    LessEq,
    Greater,
    GreaterEq,
    LParen,
    RParen,
    Comma,
    Semicolon,
    Period,
    Becomes,

    // keywords
    Odd,
    Begin,
    End,
    If,
    Then,
    While,
    Do,
    Call,
    Const,
    Var,
    Procedure,
    Write,
    Read,
    Else,
}

impl Display for TokenKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        use TokenKind::*;

        match self {
            Null => write!(f, "null"),
            Ident(s) => write!(f, "{}", s),
            Number(i) => write!(f, "{}", i),
            Plus => write!(f, "+"),
            Minus => write!(f, "-"),
            Mult => write!(f, "*"),
            Slash => write!(f, "/"),
            Equal => write!(f, "="),
            NotEqual => write!(f, "<>"),
            Less => write!(f, "<"),
            LessEq => write!(f, "<="),
            Greater => write!(f, ">"),
            GreaterEq => write!(f, ">="),
            LParen => write!(f, "("),
            RParen => write!(f, ")"),
            Comma => write!(f, ","),
            Semicolon => write!(f, ";"),
            Period => write!(f, "."),
            Becomes => write!(f, ":="),

            Odd => write!(f, "odd"),
            Begin => write!(f, "begin"),
            End => write!(f, "end"),
            If => write!(f, "if"),
            Then => write!(f, "then"),
            While => write!(f, "while"),
            Do => write!(f, "do"),
            Call => write!(f, "call"),
            Const => write!(f, "const"),
            Var => write!(f, "var"),
            Procedure => write!(f, "procedure"),
            Write => write!(f, "write"),
            Read => write!(f, "read"),
            Else => write!(f, "else"),
        }
    }
}

impl From<TokenKind> for u32 {
    fn from(kind: TokenKind) -> Self {
        kind.code()
    }
}

impl TokenKind {
    pub fn code(&self) -> u32 {
        use TokenKind::*;

        match self {
            Null => 1,
            Ident(_) => 2,
            Number(_) => 3,
            Plus => 4,
            Minus => 5,
            Mult => 6,
            Slash => 7,
            Odd => 8,
            Equal => 9,
            NotEqual => 10,
            Less => 11,
            LessEq => 12,
            Greater => 13,
            GreaterEq => 14,
            LParen => 15,
            RParen => 16,
            Comma => 17,
            Semicolon => 18,
            Period => 19,
            Becomes => 20,
            Begin => 21,
            End => 22,
            If => 23,
            Then => 24,
            While => 25,
            Do => 26,
            Call => 27,
            Const => 28,
            Var => 29,
            Procedure => 30,
            Write => 31,
            Read => 32,
            Else => 33,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Token {
    pub kind: TokenKind,
    pub line: usize,
    pub column: usize,
}

impl Display for Token {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "[{}|{}:{}] {}",
            self.kind.code(),
            self.line,
            self.column,
            self.kind,
        )
    }
}

#[derive(Debug)]
pub enum Program {
    Program(Block),
}

#[derive(Debug)]
pub struct Block {
    pub consts: Vec<(String, i32)>,
    pub vars: Vec<String>,
    pub procedures: Vec<Procedure>,
    pub statement: Statement,
}

#[derive(Debug)]
pub struct Procedure {
    pub name: String,
    pub block: Block,
}

#[derive(Debug)]
pub enum Statement {
    Assign {
        name: String,
        expr: Expression,
    },
    Call(String),
    Begin(Vec<Statement>),
    If {
        cond: Condition,
        then_branch: Box<Statement>,
        else_branch: Option<Box<Statement>>,
    },
    While {
        cond: Condition,
        body: Box<Statement>,
    },
    Read(String),
    Write(Expression),
    Empty,
}

#[derive(Debug)]
pub enum Condition {
    Odd(Expression),
    RelOp {
        left: Expression,
        op: RelOp,
        right: Expression,
    },
}

#[derive(Debug)]
pub enum RelOp {
    Eq,
    Neq,
    Lt,
    Lte,
    Gt,
    Gte,
}

#[derive(Debug)]
pub enum Expression {
    Unary {
        sign: Option<i8>,
        term: Box<Expression>,
    },
    Binary {
        left: Box<Expression>,
        op: AddOp,
        right: Box<Expression>,
    },
    Term(Term),
}

#[derive(Debug)]
pub enum AddOp {
    Plus,
    Minus,
}

#[derive(Debug)]
pub enum Term {
    Binary {
        left: Box<Term>,
        op: MulOp,
        right: Box<Term>,
    },
    Factor(Factor),
}

#[derive(Debug)]
pub enum MulOp {
    Mult,
    Div,
}

#[derive(Debug)]
pub enum Factor {
    Ident(String),
    Number(i32),
    Expr(Box<Expression>),
}

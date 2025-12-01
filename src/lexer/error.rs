#[derive(Debug)]
pub enum ErrorKind {
    NonLetterVarInitial,
    NumTooLong,
    NameTooLong,
    InvalidSymbol,
}

#[derive(Debug)]
pub struct Error {
    pub kind: ErrorKind,
    pub line: usize,
    pub column: usize,
    pub message: String,
}

pub mod error;

use crate::lexer::error::*;
use crate::token::{Token, TokenKind};

#[derive(Debug)]
#[allow(dead_code)]
pub struct Lexer<'a> {
    src: &'a str,
    chars: Vec<char>,
    pos: usize,
    line: usize,
    col: usize,
}

impl<'a> Lexer<'a> {
    pub fn new(src: &'a str) -> Self {
        Self {
            src,
            chars: src.chars().collect(),
            pos: 0,
            line: 1,
            col: 1,
        }
    }

    fn peek(&self) -> Option<char> {
        self.chars.get(self.pos).copied()
    }

    fn advance(&mut self) -> Option<char> {
        let ch = self.peek()?;
        self.pos += 1;
        if ch == '\n' {
            self.line += 1;
            self.col = 1;
        } else {
            self.col += 1;
        }
        Some(ch)
    }

    fn match_next(&mut self, expected: char) -> bool {
        if self.chars.get(self.pos) == Some(&expected) {
            self.advance();
            true
        } else {
            false
        }
    }

    fn skip_whitespace(&mut self) {
        while let Some(ch) = self.peek() {
            if ch.is_whitespace() {
                self.advance();
            } else {
                break;
            }
        }
    }

    fn skip_comment(&mut self) {
        // assumes "/*" just consumed
        while let Some(ch) = self.advance() {
            if ch == '*' && self.peek() == Some('/') {
                self.advance(); // consume '/'
                break;
            }
        }
    }

    fn keyword_or_ident(lexeme: &str) -> TokenKind {
        match lexeme {
            "odd" => TokenKind::Odd,
            "begin" => TokenKind::Begin,
            "end" => TokenKind::End,
            "if" => TokenKind::If,
            "then" => TokenKind::Then,
            "while" => TokenKind::While,
            "do" => TokenKind::Do,
            "call" => TokenKind::Call,
            "const" => TokenKind::Const,
            "var" => TokenKind::Var,
            "procedure" => TokenKind::Procedure,
            "write" => TokenKind::Write,
            "read" => TokenKind::Read,
            "else" => TokenKind::Else,
            _ => TokenKind::Ident(lexeme.to_string()),
        }
    }

    pub fn next_token(&mut self) -> Result<Option<Token>, Error> {
        self.skip_whitespace();

        let start_line = self.line;
        let start_col = self.col;

        let ch = match self.peek() {
            Some(c) => c,
            None => return Ok(None),
        };

        // Comments
        if ch == '/' && self.chars.get(self.pos + 1) == Some(&'*') {
            self.advance(); // '/'
            self.advance(); // '*'
            self.skip_comment();
            return self.next_token();
        }

        // Identifiers / keywords
        if ch.is_alphabetic() {
            let mut lexeme = String::new();
            while let Some(c) = self.peek() {
                if c.is_alphanumeric() {
                    lexeme.push(c);
                    self.advance();
                } else {
                    break;
                }
            }
            if lexeme.len() > 11 {
                return Err(Error {
                    kind: ErrorKind::NameTooLong,
                    line: start_line,
                    column: start_col,
                    message: "Name too long".into(),
                });
            }
            let kind = Self::keyword_or_ident(&lexeme);
            return Ok(Some(Token {
                kind,
                line: start_line,
                column: start_col,
            }));
        }

        // Numbers
        if ch.is_ascii_digit() {
            let mut lexeme = String::new();
            while let Some(c) = self.peek() {
                if c.is_ascii_digit() {
                    lexeme.push(c);
                    self.advance();
                } else {
                    break;
                }
            }
            if lexeme.len() > 5 {
                return Err(Error {
                    kind: ErrorKind::NumTooLong,
                    line: start_line,
                    column: start_col,
                    message: "Number too long".into(),
                });
            }
            let value = lexeme.parse::<i32>().unwrap();
            return Ok(Some(Token {
                kind: TokenKind::Number(value),
                line: start_line,
                column: start_col,
            }));
        }

        // Single / multi-char symbols (:=, <=, >=, <> etc)
        let token_kind = match ch {
            '+' => {
                self.advance();
                TokenKind::Plus
            }
            '-' => {
                self.advance();
                TokenKind::Minus
            }
            '*' => {
                self.advance();
                TokenKind::Mult
            }
            '/' => {
                self.advance();
                TokenKind::Slash
            }
            '(' => {
                self.advance();
                TokenKind::LParen
            }
            ')' => {
                self.advance();
                TokenKind::RParen
            }
            ',' => {
                self.advance();
                TokenKind::Comma
            }
            ';' => {
                self.advance();
                TokenKind::Semicolon
            }
            '.' => {
                self.advance();
                TokenKind::Period
            }
            ':' => {
                self.advance();
                if self.match_next('=') {
                    TokenKind::Becomes
                } else {
                    return Err(Error {
                        kind: ErrorKind::InvalidSymbol,
                        line: start_line,
                        column: start_col,
                        message: "Expected '=' after ':'".into(),
                    });
                }
            }
            '<' => {
                self.advance();
                if self.match_next('=') {
                    TokenKind::LessEq
                } else if self.match_next('>') {
                    TokenKind::NotEqual
                } else {
                    TokenKind::Less
                }
            }
            '>' => {
                self.advance();
                if self.match_next('=') {
                    TokenKind::GreaterEq
                } else {
                    TokenKind::Greater
                }
            }
            '=' => {
                self.advance();
                TokenKind::Equal
            }
            _ => {
                return Err(Error {
                    kind: ErrorKind::InvalidSymbol,
                    line: start_line,
                    column: start_col,
                    message: format!("Invalid symbol '{}'", ch),
                });
            }
        };

        Ok(Some(Token {
            kind: token_kind,
            line: start_line,
            column: start_col,
        }))
    }

    pub fn tokenize_all(&mut self) -> Result<Vec<Token>, Error> {
        let mut tokens = Vec::new();
        while let Some(tok) = self.next_token()? {
            tokens.push(tok);
        }
        Ok(tokens)
    }
}

pub mod error;

use crate::ast::*;
use crate::parser::error::*;
use crate::token::{Token, TokenKind};

pub struct Parser {
    tokens: Vec<Token>,
    pos: usize,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        Self { tokens, pos: 0 }
    }

    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.pos)
    }

    fn advance(&mut self) -> Option<&Token> {
        let t = self.tokens.get(self.pos);
        if t.is_some() {
            self.pos += 1;
        }
        t
    }

    fn expect_kind(&mut self, expected: &TokenKind) -> Result<Token, Error> {
        let tok = self.peek().ok_or_else(|| Error {
            message: "Unexpected end of input".into(),
            line: 0,
            column: 0,
        })?;

        if std::mem::discriminant(&tok.kind) == std::mem::discriminant(expected) {
            Ok(self.advance().unwrap().clone())
        } else {
            Err(Error {
                message: format!("Expected {:?}, found {:?}", expected, tok.kind),
                line: tok.line,
                column: tok.column,
            })
        }
    }

    pub fn parse_program(&mut self) -> Result<Program, Error> {
        let block = self.parse_block()?;

        let token = self.peek().ok_or_else(|| Error {
            message: "Expected '.' at end of program".into(),
            line: 0,
            column: 0,
        })?;

        if token.kind != TokenKind::Period {
            return Err(Error {
                message: "Expected '.' at end of program".into(),
                line: token.line,
                column: token.column,
            });
        }

        self.advance();

        Ok(Program::Program(block))
    }

    fn parse_block(&mut self) -> Result<Block, Error> {
        let mut consts = Vec::new();
        let mut vars = Vec::new();
        let mut procedures = Vec::new();

        if matches!(self.peek().map(|t| &t.kind), Some(TokenKind::Const)) {
            self.advance();

            loop {
                let ident_token = match self.advance() {
                    Some(t) => t.clone(),
                    None => {
                        return Err(Error {
                            message: "Expected identifier after const".into(),
                            line: 0,
                            column: 0,
                        });
                    }
                };

                let name = match ident_token.kind {
                    TokenKind::Ident(ref s) => s.clone(),
                    _ => {
                        return Err(Error {
                            message: "Expected identifier".into(),
                            line: ident_token.line,
                            column: ident_token.column,
                        });
                    }
                };

                self.expect_kind(&TokenKind::Equal)?;

                let num_token = self.advance().ok_or_else(|| Error {
                    message: "Expected number".into(),
                    line: 0,
                    column: 0,
                })?;

                let value = match num_token.kind {
                    TokenKind::Number(v) => v,
                    _ => {
                        return Err(Error {
                            message: "Expected number".into(),
                            line: num_token.line,
                            column: num_token.column,
                        });
                    }
                };

                consts.push((name, value));

                if matches!(self.peek().map(|t| &t.kind), Some(TokenKind::Comma)) {
                    self.advance();
                } else {
                    break;
                }
            }
            self.expect_kind(&TokenKind::Semicolon)?;
        }

        if matches!(self.peek().map(|t| &t.kind), Some(TokenKind::Var)) {
            self.advance();

            loop {
                let ident_token = self.advance().ok_or_else(|| Error {
                    message: "Expected identifier after var".into(),
                    line: 0,
                    column: 0,
                })?;

                let name = match &ident_token.kind {
                    TokenKind::Ident(s) => s.clone(),
                    _ => {
                        return Err(Error {
                            message: "Expected identifier".into(),
                            line: ident_token.line,
                            column: ident_token.column,
                        });
                    }
                };

                vars.push(name);

                if matches!(self.peek().map(|t| &t.kind), Some(TokenKind::Comma)) {
                    self.advance();
                } else {
                    break;
                }
            }

            self.expect_kind(&TokenKind::Semicolon)?;
        }

        while matches!(self.peek().map(|t| &t.kind), Some(TokenKind::Procedure)) {
            self.advance();

            let ident_token = self.advance().ok_or_else(|| Error {
                message: "Expected identifier after procedure".into(),
                line: 0,
                column: 0,
            })?;

            let name = match &ident_token.kind {
                TokenKind::Ident(s) => s.clone(),
                _ => {
                    return Err(Error {
                        message: "Expected identifier".into(),
                        line: ident_token.line,
                        column: ident_token.column,
                    });
                }
            };

            self.expect_kind(&TokenKind::Semicolon)?;

            let block = self.parse_block()?;

            self.expect_kind(&TokenKind::Semicolon)?;

            procedures.push(Procedure { name, block });
        }

        let statement = self.parse_statement()?;

        Ok(Block {
            consts,
            vars,
            procedures,
            statement,
        })
    }

    fn parse_statement(&mut self) -> Result<Statement, Error> {
        let tok = match self.peek() {
            Some(t) => t,
            None => return Ok(Statement::Empty),
        };

        match &tok.kind {
            TokenKind::Ident(_) => {
                let ident_token = self.advance().unwrap().clone();
                let name = match ident_token.kind {
                    TokenKind::Ident(s) => s,
                    _ => unreachable!(),
                };
                self.expect_kind(&TokenKind::Becomes)?;
                let expr = self.parse_expression()?;
                Ok(Statement::Assign { name, expr })
            }
            TokenKind::Call => {
                self.advance();
                let ident_token = self.advance().ok_or_else(|| Error {
                    message: "Expected identifier after call".into(),
                    line: 0,
                    column: 0,
                })?;
                let name = match &ident_token.kind {
                    TokenKind::Ident(s) => s.clone(),
                    _ => {
                        return Err(Error {
                            message: "Expected identifier after call".into(),
                            line: ident_token.line,
                            column: ident_token.column,
                        });
                    }
                };
                Ok(Statement::Call(name))
            }
            TokenKind::Begin => {
                self.advance();
                let mut statements = Vec::new();
                statements.push(self.parse_statement()?);
                while matches!(self.peek().map(|t| &t.kind), Some(TokenKind::Semicolon)) {
                    self.advance();
                    statements.push(self.parse_statement()?);
                }
                self.expect_kind(&TokenKind::End)?;
                Ok(Statement::Begin(statements))
            }
            TokenKind::If => {
                self.advance();

                let condition = self.parse_condition()?;

                self.expect_kind(&TokenKind::Then)?;

                let then_branch = Box::new(self.parse_statement()?);

                let else_branch = if matches!(self.peek().map(|t| &t.kind), Some(TokenKind::Else)) {
                    self.advance();
                    Some(Box::new(self.parse_statement()?))
                } else {
                    None
                };

                Ok(Statement::If {
                    cond: condition,
                    then_branch,
                    else_branch,
                })
            }
            TokenKind::While => {
                self.advance();

                let condition = self.parse_condition()?;

                self.expect_kind(&TokenKind::Do)?;

                let body = Box::new(self.parse_statement()?);

                Ok(Statement::While {
                    cond: condition,
                    body,
                })
            }
            TokenKind::Read => {
                self.advance();

                let ident_token = self.advance().ok_or_else(|| Error {
                    message: "Expected identifier after read".into(),
                    line: 0,
                    column: 0,
                })?;

                let name = match &ident_token.kind {
                    TokenKind::Ident(s) => s.clone(),
                    _ => {
                        return Err(Error {
                            message: "Expected identifier after read".into(),
                            line: ident_token.line,
                            column: ident_token.column,
                        });
                    }
                };

                Ok(Statement::Read(name))
            }
            TokenKind::Write => {
                self.advance();
                let expression = self.parse_expression()?;
                Ok(Statement::Write(expression))
            }
            _ => Ok(Statement::Empty),
        }
    }

    fn parse_condition(&mut self) -> Result<Condition, Error> {
        if matches!(self.peek().map(|t| &t.kind), Some(TokenKind::Odd)) {
            self.advance();
            let expr = self.parse_expression()?;
            return Ok(Condition::Odd(expr));
        }

        let left = self.parse_expression()?;

        let token = self.peek().ok_or_else(|| Error {
            message: "Expected relational operator".into(),
            line: 0,
            column: 0,
        })?;

        let op = match &token.kind {
            TokenKind::Equal => RelOp::Eq,
            TokenKind::NotEqual => RelOp::Neq,
            TokenKind::Less => RelOp::Lt,
            TokenKind::LessEq => RelOp::Lte,
            TokenKind::Greater => RelOp::Gt,
            TokenKind::GreaterEq => RelOp::Gte,
            _ => {
                return Err(Error {
                    message: format!("Expected relational operator, found {:?}", token.kind),
                    line: token.line,
                    column: token.column,
                });
            }
        };

        self.advance();

        let right = self.parse_expression()?;

        Ok(Condition::RelOp { left, op, right })
    }

    fn parse_expression(&mut self) -> Result<Expression, Error> {
        let sign = match self.peek().map(|t| &t.kind) {
            Some(TokenKind::Plus) => {
                self.advance();
                Some(1)
            }
            Some(TokenKind::Minus) => {
                self.advance();
                Some(-1)
            }
            _ => None,
        };

        let first_term = self.parse_term()?;
        let mut result = if sign.is_some() {
            Expression::Unary {
                sign,
                term: Box::new(Expression::Term(first_term)),
            }
        } else {
            Expression::Term(first_term)
        };

        while let Some(tok) = self.peek() {
            let op = match &tok.kind {
                TokenKind::Plus => AddOp::Plus,
                TokenKind::Minus => AddOp::Minus,
                _ => break,
            };

            self.advance();

            let term = self.parse_term()?;

            result = Expression::Binary {
                left: Box::new(result),
                op,
                right: Box::new(Expression::Term(term)),
            };
        }

        Ok(result)
    }

    fn parse_term(&mut self) -> Result<Term, Error> {
        let first_factor = self.parse_factor()?;
        let mut result = Term::Factor(first_factor);

        while let Some(tok) = self.peek() {
            let op = match &tok.kind {
                TokenKind::Mult => MulOp::Mult,
                TokenKind::Slash => MulOp::Div,
                _ => break,
            };
            self.advance();
            let factor = self.parse_factor()?;
            result = Term::Binary {
                left: Box::new(result),
                op,
                right: Box::new(Term::Factor(factor)),
            };
        }

        Ok(result)
    }

    fn parse_factor(&mut self) -> Result<Factor, Error> {
        let token = self.peek().ok_or_else(|| Error {
            message: "Expected factor".into(),
            line: 0,
            column: 0,
        })?;

        match &token.kind {
            TokenKind::Ident(_) => {
                let t = self.advance().unwrap().clone();
                if let TokenKind::Ident(s) = t.kind {
                    Ok(Factor::Ident(s))
                } else {
                    unreachable!()
                }
            }
            TokenKind::Number(_) => {
                let t = self.advance().unwrap().clone();
                if let TokenKind::Number(n) = t.kind {
                    Ok(Factor::Number(n))
                } else {
                    unreachable!()
                }
            }
            TokenKind::LParen => {
                self.advance();
                let expr = self.parse_expression()?;
                self.expect_kind(&TokenKind::RParen)?;
                Ok(Factor::Expr(Box::new(expr)))
            }
            _ => Err(Error {
                message: format!("Expected factor, found {:?}", token.kind),
                line: token.line,
                column: token.column,
            }),
        }
    }
}

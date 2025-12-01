pub mod instruction;
pub mod symbol;

use crate::ast::*;
use crate::codegen::instruction::*;
use crate::codegen::symbol::*;

/// Code Generator for PL/0
///
/// Memory Layout:
/// - Stack-based architecture with activation records
/// - Each activation record contains: return address, dynamic link, static link, locals
///
/// Register Allocation:
/// - Uses a stack machine model (no explicit registers)
/// - All operations work on top of the stack
pub struct CodeGen {
    code: Vec<Instruction>,
    symbols: SymbolTable,
    current_level: i32,
}

impl CodeGen {
    pub fn new() -> Self {
        Self {
            code: Vec::new(),
            symbols: SymbolTable::new(),
            current_level: 0,
        }
    }

    pub fn generate(&mut self, program: &Program) -> Vec<Instruction> {
        match program {
            Program::Program(block) => {
                // JMP to main code (address will be patched)
                let jmp_addr = self.emit(Instruction::JMP(0));
                self.gen_block(block);
                self.emit(Instruction::OPR(0, Operation::Return));
                // Patch the initial jump
                if let Instruction::JMP(_) = &self.code[jmp_addr] {
                    self.code[jmp_addr] = Instruction::JMP(self.code.len() as i32);
                }
                // Re-generate with correct entry point
                self.code.clear();
                self.symbols = SymbolTable::new();
                let jmp_addr = self.emit(Instruction::JMP(0));
                self.gen_block(block);
                self.emit(Instruction::OPR(0, Operation::Return));
                self.code[jmp_addr] = Instruction::JMP(jmp_addr as i32 + 1);
            }
        }
        self.code.clone()
    }

    fn emit(&mut self, instr: Instruction) -> usize {
        let addr = self.code.len();
        self.code.push(instr);
        addr
    }

    fn gen_block(&mut self, block: &Block) {
        let saved_symbols_len = self.symbols.len();
        let jmp_addr = self.emit(Instruction::JMP(0));

        // Process constants
        for (name, value) in &block.consts {
            self.symbols.define(Symbol {
                name: name.clone(),
                kind: SymbolKind::Const(*value),
                level: self.current_level,
                address: 0,
            });
        }

        // Process variables
        let mut var_offset = 3; // Skip RA, DL, SL in activation record
        for name in &block.vars {
            self.symbols.define(Symbol {
                name: name.clone(),
                kind: SymbolKind::Var,
                level: self.current_level,
                address: var_offset,
            });
            var_offset += 1;
        }

        // Process procedures
        for proc in &block.procedures {
            let proc_addr = self.code.len() as i32;
            self.symbols.define(Symbol {
                name: proc.name.clone(),
                kind: SymbolKind::Procedure,
                level: self.current_level,
                address: proc_addr,
            });
            self.current_level += 1;
            self.gen_block(&proc.block);
            self.emit(Instruction::OPR(0, Operation::Return));
            self.current_level -= 1;
        }

        // Patch the jump and generate INT for space allocation
        self.code[jmp_addr] = Instruction::JMP(self.code.len() as i32);
        self.emit(Instruction::INT(var_offset)); // Allocate space for locals

        // Generate statement code
        self.gen_statement(&block.statement);

        // Restore symbol table
        self.symbols.truncate(saved_symbols_len);
    }

    fn gen_statement(&mut self, stmt: &Statement) {
        match stmt {
            Statement::Assign { name, expr } => {
                self.gen_expression(expr);
                if let Some(sym) = self.symbols.lookup(name) {
                    let level_diff = self.current_level - sym.level;
                    self.emit(Instruction::STO(level_diff, sym.address));
                }
            }
            Statement::Call(name) => {
                if let Some(sym) = self.symbols.lookup(name) {
                    let level_diff = self.current_level - sym.level;
                    self.emit(Instruction::CAL(level_diff, sym.address));
                }
            }
            Statement::Begin(statements) => {
                for s in statements {
                    self.gen_statement(s);
                }
            }
            Statement::If {
                cond,
                then_branch,
                else_branch,
            } => {
                self.gen_condition(cond);
                let jpc_addr = self.emit(Instruction::JPC(0));
                self.gen_statement(then_branch);

                if let Some(else_stmt) = else_branch {
                    let jmp_addr = self.emit(Instruction::JMP(0));
                    self.code[jpc_addr] = Instruction::JPC(self.code.len() as i32);
                    self.gen_statement(else_stmt);
                    self.code[jmp_addr] = Instruction::JMP(self.code.len() as i32);
                } else {
                    self.code[jpc_addr] = Instruction::JPC(self.code.len() as i32);
                }
            }
            Statement::While { cond, body } => {
                let loop_addr = self.code.len() as i32;
                self.gen_condition(cond);
                let jpc_addr = self.emit(Instruction::JPC(0));
                self.gen_statement(body);
                self.emit(Instruction::JMP(loop_addr));
                self.code[jpc_addr] = Instruction::JPC(self.code.len() as i32);
            }
            Statement::Read(name) => {
                self.emit(Instruction::SIO(0, SioOp::Read));
                if let Some(sym) = self.symbols.lookup(name) {
                    let level_diff = self.current_level - sym.level;
                    self.emit(Instruction::STO(level_diff, sym.address));
                }
            }
            Statement::Write(expr) => {
                self.gen_expression(expr);
                self.emit(Instruction::SIO(0, SioOp::Write));
            }
            Statement::Empty => {}
        }
    }

    fn gen_condition(&mut self, cond: &Condition) {
        match cond {
            Condition::Odd(expr) => {
                self.gen_expression(expr);
                self.emit(Instruction::OPR(0, Operation::Odd));
            }
            Condition::RelOp { left, op, right } => {
                self.gen_expression(left);
                self.gen_expression(right);
                let operation = match op {
                    RelOp::Eq => Operation::Eql,
                    RelOp::Neq => Operation::Neq,
                    RelOp::Lt => Operation::Lss,
                    RelOp::Lte => Operation::Leq,
                    RelOp::Gt => Operation::Gtr,
                    RelOp::Gte => Operation::Geq,
                };
                self.emit(Instruction::OPR(0, operation));
            }
        }
    }

    fn gen_expression(&mut self, expr: &Expression) {
        match expr {
            Expression::Unary { sign, term } => {
                self.gen_expression(term);
                if let Some(-1) = sign {
                    self.emit(Instruction::OPR(0, Operation::Neg));
                }
            }
            Expression::Binary { left, op, right } => {
                self.gen_expression(left);
                self.gen_expression(right);
                match op {
                    AddOp::Plus => self.emit(Instruction::OPR(0, Operation::Add)),
                    AddOp::Minus => self.emit(Instruction::OPR(0, Operation::Sub)),
                };
            }
            Expression::Term(term) => {
                self.gen_term(term);
            }
        }
    }

    fn gen_term(&mut self, term: &Term) {
        match term {
            Term::Binary { left, op, right } => {
                self.gen_term(left);
                self.gen_term(right);
                match op {
                    MulOp::Mult => self.emit(Instruction::OPR(0, Operation::Mul)),
                    MulOp::Div => self.emit(Instruction::OPR(0, Operation::Div)),
                };
            }
            Term::Factor(factor) => {
                self.gen_factor(factor);
            }
        }
    }

    fn gen_factor(&mut self, factor: &Factor) {
        match factor {
            Factor::Ident(name) => {
                if let Some(sym) = self.symbols.lookup(name) {
                    match sym.kind {
                        SymbolKind::Const(val) => {
                            self.emit(Instruction::LIT(val));
                        }
                        SymbolKind::Var => {
                            let level_diff = self.current_level - sym.level;
                            self.emit(Instruction::LOD(level_diff, sym.address));
                        }
                        SymbolKind::Procedure => {
                            // Procedures cannot be used as values
                        }
                    }
                }
            }
            Factor::Number(n) => {
                self.emit(Instruction::LIT(*n));
            }
            Factor::Expr(expr) => {
                self.gen_expression(expr);
            }
        }
    }

    pub fn get_code(&self) -> &[Instruction] {
        &self.code
    }
}

impl Default for CodeGen {
    fn default() -> Self {
        Self::new()
    }
}

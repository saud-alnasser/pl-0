use std::fmt;

/// P-machine operations for the OPR instruction
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Operation {
    Return = 0,  // Return from subroutine
    Neg = 1,     // Negate
    Add = 2,     // Addition
    Sub = 3,     // Subtraction
    Mul = 4,     // Multiplication
    Div = 5,     // Integer division
    Odd = 6,     // Test if odd
    Mod = 7,     // Modulo
    Eql = 8,     // Equal
    Neq = 9,     // Not equal
    Lss = 10,    // Less than
    Geq = 11,    // Greater or equal
    Gtr = 12,    // Greater than
    Leq = 13,    // Less or equal
}

/// System I/O operations
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SioOp {
    Write = 1,  // Write value to output
    Read = 2,   // Read value from input
    Halt = 3,   // Halt the program
}

/// P-machine instructions
/// 
/// The P-machine is a stack-based virtual machine with the following instructions:
/// - LIT: Push a literal value onto the stack
/// - OPR: Perform an arithmetic or logical operation
/// - LOD: Load a variable onto the stack
/// - STO: Store top of stack to a variable
/// - CAL: Call a procedure
/// - INT: Increment the stack pointer (allocate space)
/// - JMP: Unconditional jump
/// - JPC: Jump if condition is false (top of stack is 0)
/// - SIO: System I/O operation
#[derive(Debug, Clone, PartialEq)]
pub enum Instruction {
    /// LIT 0, M - Push literal M onto stack
    LIT(i32),
    /// OPR 0, M - Execute operation M
    OPR(i32, Operation),
    /// LOD L, M - Load value from level L, offset M
    LOD(i32, i32),
    /// STO L, M - Store value to level L, offset M
    STO(i32, i32),
    /// CAL L, M - Call procedure at level L, address M
    CAL(i32, i32),
    /// INT 0, M - Allocate M locals
    INT(i32),
    /// JMP 0, M - Jump to address M
    JMP(i32),
    /// JPC 0, M - Jump to M if top of stack is 0
    JPC(i32),
    /// SIO 0, M - System I/O operation
    SIO(i32, SioOp),
}

impl fmt::Display for Instruction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Instruction::LIT(m) => write!(f, "LIT 0 {}", m),
            Instruction::OPR(l, op) => write!(f, "OPR {} {}", l, *op as i32),
            Instruction::LOD(l, m) => write!(f, "LOD {} {}", l, m),
            Instruction::STO(l, m) => write!(f, "STO {} {}", l, m),
            Instruction::CAL(l, m) => write!(f, "CAL {} {}", l, m),
            Instruction::INT(m) => write!(f, "INT 0 {}", m),
            Instruction::JMP(m) => write!(f, "JMP 0 {}", m),
            Instruction::JPC(m) => write!(f, "JPC 0 {}", m),
            Instruction::SIO(l, op) => write!(f, "SIO {} {}", l, *op as i32),
        }
    }
}

impl Instruction {
    /// Get the opcode of this instruction
    pub fn opcode(&self) -> i32 {
        match self {
            Instruction::LIT(_) => 1,
            Instruction::OPR(_, _) => 2,
            Instruction::LOD(_, _) => 3,
            Instruction::STO(_, _) => 4,
            Instruction::CAL(_, _) => 5,
            Instruction::INT(_) => 6,
            Instruction::JMP(_) => 7,
            Instruction::JPC(_) => 8,
            Instruction::SIO(_, _) => 9,
        }
    }

    /// Get the L (level) field
    pub fn level(&self) -> i32 {
        match self {
            Instruction::LIT(_) => 0,
            Instruction::OPR(l, _) => *l,
            Instruction::LOD(l, _) => *l,
            Instruction::STO(l, _) => *l,
            Instruction::CAL(l, _) => *l,
            Instruction::INT(_) => 0,
            Instruction::JMP(_) => 0,
            Instruction::JPC(_) => 0,
            Instruction::SIO(l, _) => *l,
        }
    }

    /// Get the M (modifier) field
    pub fn modifier(&self) -> i32 {
        match self {
            Instruction::LIT(m) => *m,
            Instruction::OPR(_, op) => *op as i32,
            Instruction::LOD(_, m) => *m,
            Instruction::STO(_, m) => *m,
            Instruction::CAL(_, m) => *m,
            Instruction::INT(m) => *m,
            Instruction::JMP(m) => *m,
            Instruction::JPC(m) => *m,
            Instruction::SIO(_, op) => *op as i32,
        }
    }
}


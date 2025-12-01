/// Symbol kind (constant, variable, or procedure)
#[derive(Debug, Clone)]
pub enum SymbolKind {
    Const(i32),
    Var,
    Procedure,
}

/// Symbol table entry
#[derive(Debug, Clone)]
pub struct Symbol {
    pub name: String,
    pub kind: SymbolKind,
    pub level: i32,
    pub address: i32,
}

/// Symbol table for tracking identifiers during code generation
/// 
/// Uses a simple linear table with scope management via truncation.
/// The symbol table stores:
/// - Constants: name and value
/// - Variables: name, scope level, and stack offset
/// - Procedures: name, scope level, and code address
#[derive(Debug)]
pub struct SymbolTable {
    symbols: Vec<Symbol>,
}

impl SymbolTable {
    pub fn new() -> Self {
        Self {
            symbols: Vec::new(),
        }
    }

    /// Define a new symbol in the table
    pub fn define(&mut self, symbol: Symbol) {
        self.symbols.push(symbol);
    }

    /// Look up a symbol by name (searches from end to beginning for proper scoping)
    pub fn lookup(&self, name: &str) -> Option<Symbol> {
        self.symbols
            .iter()
            .rev()
            .find(|s| s.name == name)
            .cloned()
    }

    /// Get the current number of symbols
    pub fn len(&self) -> usize {
        self.symbols.len()
    }

    /// Check if the symbol table is empty
    pub fn is_empty(&self) -> bool {
        self.symbols.is_empty()
    }

    /// Truncate the symbol table to restore a previous scope
    pub fn truncate(&mut self, len: usize) {
        self.symbols.truncate(len);
    }
}

impl Default for SymbolTable {
    fn default() -> Self {
        Self::new()
    }
}


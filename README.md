# PL/0 Compiler

A complete compiler implementation for the PL/0 programming language, featuring a lexical analyzer (scanner), recursive descent parser, and P-machine code generator.

## Table of Contents

1. [Project Overview](#project-overview)
2. [Environment Setup](#environment-setup)
3. [How to Build and Run](#how-to-build-and-run)
4. [Part 1: Scanner (Lexical Analyzer)](#part-1-scanner-lexical-analyzer)
5. [Part 2: Parser (Recursive Descent)](#part-2-parser-recursive-descent)
6. [Part 3: Code Generation](#part-3-code-generation)
7. [Sample Test Cases](#sample-test-cases)
8. [Tool Selection Rationale](#tool-selection-rationale)

---

## Project Overview

This project implements a complete compiler for PL/0, a simple procedural programming language designed by Niklaus Wirth. The compiler consists of three main phases:

1. **Lexical Analysis (Scanner)** - Tokenizes source code into lexemes
2. **Syntax Analysis (Parser)** - Builds an Abstract Syntax Tree (AST)
3. **Code Generation** - Produces P-machine virtual machine code

### Project Structure

```
pl-0/
├── src/
│   ├── main.rs              # Compiler driver program
│   ├── lib.rs               # Library module declarations
│   ├── token.rs             # Token definitions and codes
│   ├── ast.rs               # Abstract Syntax Tree definitions
│   ├── lexer/
│   │   ├── mod.rs           # Lexical analyzer implementation
│   │   └── error.rs         # Lexer error types
│   ├── parser/
│   │   ├── mod.rs           # Recursive descent parser
│   │   └── error.rs         # Parser error types
│   └── codegen/
│       ├── mod.rs           # Code generator implementation
│       ├── instruction.rs   # P-machine instruction definitions
│       └── symbol.rs        # Symbol table implementation
├── samples/                  # Test input files
├── Cargo.toml               # Rust project configuration
└── README.md                # This documentation
```

---

## Environment Setup

### Prerequisites

1. **Rust Programming Language** (version 1.70 or higher)

   - Download from: https://rustup.rs/
   - Installation command (Windows/Linux/macOS):
     ```bash
     curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
     ```
   - For Windows, download and run `rustup-init.exe`

2. **Verify Installation**
   ```bash
   rustc --version
   cargo --version
   ```

### No Additional Dependencies Required

The compiler is implemented in pure Rust with no external dependencies beyond the standard library.

---

## How to Build and Run

### Step 1: Build the Compiler

```bash
cd pl-0
cargo build --release
```

### Step 2: Run the Compiler

```bash
# Basic usage (shows generated P-code)
cargo run -- <source_file.pl-0>

# Show lexer output only
cargo run -- <source_file.pl-0> --lex

# Show parser output only
cargo run -- <source_file.pl-0> --parse

# Show all compilation stages
cargo run -- <source_file.pl-0> --all
```

### Command Line Options

| Option        | Description                        |
| ------------- | ---------------------------------- |
| `-l, --lex`   | Display lexer output (token list)  |
| `-p, --parse` | Display parser output (AST)        |
| `-c, --code`  | Display generated P-code (default) |
| `-a, --all`   | Display all compilation stages     |

---

## Part 1: Scanner (Lexical Analyzer)

### 1.1 Scanner Description

The scanner performs lexical analysis on PL/0 source code, converting the character stream into a sequence of tokens. It handles:

- **Identifiers**: Variable and procedure names (max 11 characters)
- **Numbers**: Integer literals (max 5 digits)
- **Keywords**: `const`, `var`, `procedure`, `begin`, `end`, `if`, `then`, `else`, `while`, `do`, `call`, `read`, `write`, `odd`
- **Operators**: `+`, `-`, `*`, `/`, `=`, `<>`, `<`, `<=`, `>`, `>=`, `:=`
- **Delimiters**: `(`, `)`, `,`, `;`, `.`
- **Comments**: `/* ... */` (ignored)
- **Whitespace**: Spaces, tabs, newlines (ignored)

### 1.2 Token Codes

| Token      | Code | Token      | Code | Token        | Code |
| ---------- | ---- | ---------- | ---- | ------------ | ---- |
| nulsym     | 1    | identsym   | 2    | numbersym    | 3    |
| plussym    | 4    | minussym   | 5    | multsym      | 6    |
| slashsym   | 7    | oddsym     | 8    | eqlsym       | 9    |
| neqsym     | 10   | lessym     | 11   | leqsym       | 12   |
| gtrsym     | 13   | geqsym     | 14   | lparentsym   | 15   |
| rparentsym | 16   | commasym   | 17   | semicolonsym | 18   |
| periodsym  | 19   | becomessym | 20   | beginsym     | 21   |
| endsym     | 22   | ifsym      | 23   | thensym      | 24   |
| whilesym   | 25   | dosym      | 26   | callsym      | 27   |
| constsym   | 28   | varsym     | 29   | procsym      | 30   |
| writesym   | 31   | readsym    | 32   | elsesym      | 33   |

### 1.3 Lexical Errors

| Error Code              | Description                         |
| ----------------------- | ----------------------------------- |
| `NONLETTER_VAR_INITIAL` | Variable does not start with letter |
| `NUM_TOO_LONG`          | Number exceeds 5 digits             |
| `NAME_TOO_LONG`         | Identifier exceeds 11 characters    |
| `INV_SYM`               | Invalid/unrecognized symbol         |

### 1.4 Scanner Pseudocode

```
PROCEDURE Scanner(source_code):
    tokens = empty list
    pos = 0
    line = 1
    column = 1

    WHILE pos < length(source_code):
        ch = source_code[pos]

        // Skip whitespace
        IF ch is whitespace:
            IF ch == '\n':
                line = line + 1
                column = 1
            ELSE:
                column = column + 1
            pos = pos + 1
            CONTINUE

        // Skip comments /* ... */
        IF ch == '/' AND next_char == '*':
            pos = pos + 2
            WHILE NOT (current_char == '*' AND next_char == '/'):
                IF current_char == '\n':
                    line = line + 1
                pos = pos + 1
            pos = pos + 2  // Skip closing */
            CONTINUE

        // Recognize identifiers and keywords
        IF ch is alphabetic:
            lexeme = ""
            start_col = column
            WHILE current_char is alphanumeric:
                lexeme = lexeme + current_char
                pos = pos + 1
                column = column + 1

            IF length(lexeme) > 11:
                RETURN Error(NAME_TOO_LONG, line, start_col)

            IF lexeme IN keywords:
                token_type = keyword_code(lexeme)
            ELSE:
                token_type = identsym (2)

            tokens.append(Token(token_type, lexeme, line, start_col))
            CONTINUE

        // Recognize numbers
        IF ch is digit:
            lexeme = ""
            start_col = column
            WHILE current_char is digit:
                lexeme = lexeme + current_char
                pos = pos + 1
                column = column + 1

            IF length(lexeme) > 5:
                RETURN Error(NUM_TOO_LONG, line, start_col)

            tokens.append(Token(numbersym, lexeme, line, start_col))
            CONTINUE

        // Recognize operators and delimiters
        start_col = column
        SWITCH ch:
            CASE '+': token = plussym; pos++; column++
            CASE '-': token = minussym; pos++; column++
            CASE '*': token = multsym; pos++; column++
            CASE '/': token = slashsym; pos++; column++
            CASE '(': token = lparentsym; pos++; column++
            CASE ')': token = rparentsym; pos++; column++
            CASE ',': token = commasym; pos++; column++
            CASE ';': token = semicolonsym; pos++; column++
            CASE '.': token = periodsym; pos++; column++
            CASE '=': token = eqlsym; pos++; column++
            CASE ':':
                pos++; column++
                IF current_char == '=':
                    token = becomessym; pos++; column++
                ELSE:
                    RETURN Error(INV_SYM, line, start_col)
            CASE '<':
                pos++; column++
                IF current_char == '=':
                    token = leqsym; pos++; column++
                ELSE IF current_char == '>':
                    token = neqsym; pos++; column++
                ELSE:
                    token = lessym
            CASE '>':
                pos++; column++
                IF current_char == '=':
                    token = geqsym; pos++; column++
                ELSE:
                    token = gtrsym
            DEFAULT:
                RETURN Error(INV_SYM, line, start_col)

        tokens.append(Token(token, ch, line, start_col))

    RETURN tokens
END PROCEDURE
```

### 1.5 Scanner State Transition Diagram

```
                    ┌─────────────────────────────────────────┐
                    │              START                       │
                    └─────────────────────────────────────────┘
                                      │
           ┌──────────────────────────┼──────────────────────────┐
           │                          │                          │
           ▼                          ▼                          ▼
    ┌─────────────┐           ┌─────────────┐           ┌─────────────┐
    │  WHITESPACE │           │   LETTER    │           │    DIGIT    │
    │   (skip)    │           │             │           │             │
    └─────────────┘           └─────────────┘           └─────────────┘
                                      │                          │
                                      ▼                          ▼
                              ┌─────────────┐           ┌─────────────┐
                              │ IDENTIFIER/ │           │   NUMBER    │
                              │  KEYWORD    │           │  (max 5)    │
                              │  (max 11)   │           └─────────────┘
                              └─────────────┘
                                      │
                    ┌─────────────────┼─────────────────┐
                    ▼                 ▼                 ▼
            ┌─────────────┐   ┌─────────────┐   ┌─────────────┐
            │   KEYWORD   │   │ IDENTIFIER  │   │   SYMBOL    │
            │   TOKEN     │   │   TOKEN     │   │   TOKEN     │
            └─────────────┘   └─────────────┘   └─────────────┘
```

---

## Part 2: Parser (Recursive Descent)

### 2.1 Parser Description

The parser implements a recursive descent parsing algorithm that:

- Consumes tokens produced by the scanner
- Validates syntactic correctness against PL/0 grammar
- Builds an Abstract Syntax Tree (AST) for code generation
- Reports syntax errors with line and column information

### 2.2 PL/0 Grammar (EBNF)

```ebnf
program     = block "." .
block       = [ "const" ident "=" number { "," ident "=" number } ";" ]
              [ "var" ident { "," ident } ";" ]
              { "procedure" ident ";" block ";" }
              statement .
statement   = [ ident ":=" expression
              | "call" ident
              | "begin" statement { ";" statement } "end"
              | "if" condition "then" statement [ "else" statement ]
              | "while" condition "do" statement
              | "read" ident
              | "write" expression ] .
condition   = "odd" expression
              | expression ( "=" | "<>" | "<" | "<=" | ">" | ">=" ) expression .
expression  = [ "+" | "-" ] term { ( "+" | "-" ) term } .
term        = factor { ( "*" | "/" ) factor } .
factor      = ident | number | "(" expression ")" .
```

### 2.3 Recursive Descent Parser Pseudocode

```
PROCEDURE parse_program():
    block = parse_block()
    expect(periodsym)
    RETURN Program(block)
END PROCEDURE

PROCEDURE parse_block():
    consts = empty list
    vars = empty list
    procedures = empty list

    // Parse constant declarations
    IF current_token == constsym:
        advance()
        REPEAT:
            name = expect(identsym)
            expect(eqlsym)
            value = expect(numbersym)
            consts.append((name, value))
        UNTIL current_token != commasym
        expect(semicolonsym)

    // Parse variable declarations
    IF current_token == varsym:
        advance()
        REPEAT:
            name = expect(identsym)
            vars.append(name)
        UNTIL current_token != commasym
        expect(semicolonsym)

    // Parse procedure declarations
    WHILE current_token == procsym:
        advance()
        name = expect(identsym)
        expect(semicolonsym)
        proc_block = parse_block()
        expect(semicolonsym)
        procedures.append(Procedure(name, proc_block))

    // Parse statement
    statement = parse_statement()

    RETURN Block(consts, vars, procedures, statement)
END PROCEDURE

PROCEDURE parse_statement():
    SWITCH current_token:
        CASE identsym:
            name = advance()
            expect(becomessym)
            expr = parse_expression()
            RETURN AssignStatement(name, expr)

        CASE callsym:
            advance()
            name = expect(identsym)
            RETURN CallStatement(name)

        CASE beginsym:
            advance()
            statements = [parse_statement()]
            WHILE current_token == semicolonsym:
                advance()
                statements.append(parse_statement())
            expect(endsym)
            RETURN BeginStatement(statements)

        CASE ifsym:
            advance()
            condition = parse_condition()
            expect(thensym)
            then_branch = parse_statement()
            else_branch = NULL
            IF current_token == elsesym:
                advance()
                else_branch = parse_statement()
            RETURN IfStatement(condition, then_branch, else_branch)

        CASE whilesym:
            advance()
            condition = parse_condition()
            expect(dosym)
            body = parse_statement()
            RETURN WhileStatement(condition, body)

        CASE readsym:
            advance()
            name = expect(identsym)
            RETURN ReadStatement(name)

        CASE writesym:
            advance()
            expr = parse_expression()
            RETURN WriteStatement(expr)

        DEFAULT:
            RETURN EmptyStatement()
END PROCEDURE

PROCEDURE parse_condition():
    IF current_token == oddsym:
        advance()
        expr = parse_expression()
        RETURN OddCondition(expr)

    left = parse_expression()
    op = current_token  // Must be relational operator
    IF op NOT IN {eqlsym, neqsym, lessym, leqsym, gtrsym, geqsym}:
        ERROR("Expected relational operator")
    advance()
    right = parse_expression()
    RETURN RelOpCondition(left, op, right)
END PROCEDURE

PROCEDURE parse_expression():
    sign = NULL
    IF current_token IN {plussym, minussym}:
        sign = current_token
        advance()

    result = parse_term()

    IF sign == minussym:
        result = UnaryMinus(result)

    WHILE current_token IN {plussym, minussym}:
        op = current_token
        advance()
        right = parse_term()
        result = BinaryExpr(result, op, right)

    RETURN result
END PROCEDURE

PROCEDURE parse_term():
    result = parse_factor()

    WHILE current_token IN {multsym, slashsym}:
        op = current_token
        advance()
        right = parse_factor()
        result = BinaryTerm(result, op, right)

    RETURN result
END PROCEDURE

PROCEDURE parse_factor():
    SWITCH current_token:
        CASE identsym:
            name = advance()
            RETURN IdentFactor(name)

        CASE numbersym:
            value = advance()
            RETURN NumberFactor(value)

        CASE lparentsym:
            advance()
            expr = parse_expression()
            expect(rparentsym)
            RETURN ExprFactor(expr)

        DEFAULT:
            ERROR("Expected factor")
END PROCEDURE
```

---

## Part 3: Code Generation

### 3.1 Overview

The code generator transforms the Abstract Syntax Tree (AST) into P-machine instructions. The P-machine is a stack-based virtual machine designed for executing PL/0 programs.

### 3.2 Register Allocation Scheme

**Stack Machine Model (No Explicit Registers)**

The P-machine uses a pure stack-based architecture:

- All operands are pushed onto the stack
- Operations consume operands from the stack top
- Results are pushed back onto the stack
- No explicit register allocation/deallocation needed

This simplifies code generation as there's no need for:

- Register allocation algorithms (graph coloring, linear scan)
- Register spilling to memory
- Register liveness analysis

### 3.3 Memory Usage Scheme (Stack-Based)

#### Activation Record Layout

Each procedure call creates an activation record (stack frame) with the following structure:

```
┌─────────────────────────────────────┐  High Address
│     Local Variables                 │  Offset 3+n
│     ...                             │
│     Local Variable 1                │  Offset 3
├─────────────────────────────────────┤
│     Static Link (SL)                │  Offset 2
│     Dynamic Link (DL)               │  Offset 1
│     Return Address (RA)             │  Offset 0
└─────────────────────────────────────┘  Low Address (Base)
```

| Component           | Offset | Description                               |
| ------------------- | ------ | ----------------------------------------- |
| Return Address (RA) | 0      | Address to return to after procedure ends |
| Dynamic Link (DL)   | 1      | Pointer to caller's activation record     |
| Static Link (SL)    | 2      | Pointer to lexically enclosing scope      |
| Local Variables     | 3+     | Space for declared variables              |

#### Variable Memory Allocation

- **Constants**: Inlined as literal values (LIT instruction)
- **Variables**: Allocated in activation record starting at offset 3
- **Temporary Values**: Stored on the expression stack (top of stack)

### 3.4 P-Machine Instructions

| Opcode | Mnemonic | L   | M   | Description                             |
| ------ | -------- | --- | --- | --------------------------------------- |
| 1      | LIT      | 0   | M   | Push literal value M onto stack         |
| 2      | OPR      | 0   | M   | Execute operation M (see below)         |
| 3      | LOD      | L   | M   | Load value from level L, offset M       |
| 4      | STO      | L   | M   | Store top of stack to level L, offset M |
| 5      | CAL      | L   | M   | Call procedure at address M             |
| 6      | INT      | 0   | M   | Allocate M words on stack               |
| 7      | JMP      | 0   | M   | Jump to address M                       |
| 8      | JPC      | 0   | M   | Jump to M if top of stack is 0          |
| 9      | SIO      | 0   | 1   | Write top of stack to output            |
| 9      | SIO      | 0   | 2   | Read input to top of stack              |
| 9      | SIO      | 0   | 3   | Halt the program                        |

#### OPR Operations (Opcode 2)

| M   | Operation | Description                         |
| --- | --------- | ----------------------------------- |
| 0   | RET       | Return from procedure               |
| 1   | NEG       | Negate top of stack                 |
| 2   | ADD       | Add top two stack values            |
| 3   | SUB       | Subtract top two stack values       |
| 4   | MUL       | Multiply top two stack values       |
| 5   | DIV       | Integer divide top two stack values |
| 6   | ODD       | Check if top of stack is odd        |
| 7   | MOD       | Modulo of top two stack values      |
| 8   | EQL       | Test equality                       |
| 9   | NEQ       | Test inequality                     |
| 10  | LSS       | Test less than                      |
| 11  | GEQ       | Test greater or equal               |
| 12  | GTR       | Test greater than                   |
| 13  | LEQ       | Test less or equal                  |

### 3.5 Code Generation Phases

The code generator operates in a single pass over the AST with the following phases:

#### Phase 1: Symbol Table Construction

- Processes `const`, `var`, and `procedure` declarations
- Assigns memory addresses to variables (offset from base pointer)
- Records procedure entry points

#### Phase 2: Code Emission

- Traverses AST nodes
- Emits appropriate P-machine instructions
- Handles forward references via backpatching

### 3.6 Semantic Actions Mapping

| AST Node               | Semantic Action                                               | Generated Code                                      |
| ---------------------- | ------------------------------------------------------------- | --------------------------------------------------- |
| **Block**              | Allocate space, process declarations, generate statement code | `JMP`, `INT`, statement code, `OPR 0 0`             |
| **Const Declaration**  | Add to symbol table with value                                | (No code - inlined as LIT)                          |
| **Var Declaration**    | Add to symbol table with offset                               | (No code - space allocated by INT)                  |
| **Procedure**          | Record entry point, generate body                             | Procedure code + `OPR 0 0`                          |
| **Assign Statement**   | Evaluate expression, store result                             | Expression code + `STO L M`                         |
| **Call Statement**     | Look up procedure, generate call                              | `CAL L M`                                           |
| **Begin/End**          | Generate code for each statement                              | Statement1 code; Statement2 code; ...               |
| **If Statement**       | Evaluate condition, conditional jump                          | Condition + `JPC` + then code [+ `JMP` + else code] |
| **While Statement**    | Loop with condition check                                     | Loop: Condition + `JPC` exit + body + `JMP` Loop    |
| **Read Statement**     | Read input, store to variable                                 | `SIO 0 2` + `STO L M`                               |
| **Write Statement**    | Evaluate expression, write output                             | Expression code + `SIO 0 1`                         |
| **Odd Condition**      | Evaluate expression, check oddness                            | Expression + `OPR 0 6`                              |
| **RelOp Condition**    | Evaluate both sides, compare                                  | Left + Right + `OPR 0 op`                           |
| **Binary Expression**  | Evaluate operands, apply operator                             | Left + Right + `OPR 0 op`                           |
| **Unary Minus**        | Evaluate expression, negate                                   | Expression + `OPR 0 1`                              |
| **Identifier Factor**  | Load variable or constant                                     | `LOD L M` or `LIT 0 value`                          |
| **Number Factor**      | Push literal value                                            | `LIT 0 value`                                       |
| **Parenthesized Expr** | Evaluate inner expression                                     | Inner expression code                               |

### 3.7 Code Generation Pseudocode

```
PROCEDURE generate(program):
    emit(JMP, 0, 0)  // Jump to main, will be patched
    gen_block(program.block)
    emit(OPR, 0, 0)  // Return/Halt
    patch_jump(0, current_address)  // Patch initial jump
END PROCEDURE

PROCEDURE gen_block(block):
    saved_symbols = symbol_table.size()
    jump_addr = emit(JMP, 0, 0)  // Jump over procedures

    // Add constants to symbol table
    FOR EACH (name, value) IN block.consts:
        symbol_table.add(name, CONST, value, current_level)

    // Add variables to symbol table
    offset = 3
    FOR EACH name IN block.vars:
        symbol_table.add(name, VAR, offset, current_level)
        offset = offset + 1

    // Generate procedure code
    FOR EACH proc IN block.procedures:
        symbol_table.add(proc.name, PROC, current_address, current_level)
        current_level = current_level + 1
        gen_block(proc.block)
        emit(OPR, 0, 0)  // Return
        current_level = current_level - 1

    // Patch jump and allocate space
    patch_jump(jump_addr, current_address)
    emit(INT, 0, offset)  // Allocate local variables

    // Generate statement code
    gen_statement(block.statement)

    // Restore symbol table
    symbol_table.truncate(saved_symbols)
END PROCEDURE

PROCEDURE gen_statement(stmt):
    SWITCH type(stmt):
        CASE AssignStatement:
            gen_expression(stmt.expr)
            symbol = symbol_table.lookup(stmt.name)
            emit(STO, current_level - symbol.level, symbol.offset)

        CASE CallStatement:
            symbol = symbol_table.lookup(stmt.name)
            emit(CAL, current_level - symbol.level, symbol.address)

        CASE BeginStatement:
            FOR EACH s IN stmt.statements:
                gen_statement(s)

        CASE IfStatement:
            gen_condition(stmt.condition)
            jpc_addr = emit(JPC, 0, 0)
            gen_statement(stmt.then_branch)
            IF stmt.else_branch != NULL:
                jmp_addr = emit(JMP, 0, 0)
                patch_jump(jpc_addr, current_address)
                gen_statement(stmt.else_branch)
                patch_jump(jmp_addr, current_address)
            ELSE:
                patch_jump(jpc_addr, current_address)

        CASE WhileStatement:
            loop_addr = current_address
            gen_condition(stmt.condition)
            jpc_addr = emit(JPC, 0, 0)
            gen_statement(stmt.body)
            emit(JMP, 0, loop_addr)
            patch_jump(jpc_addr, current_address)

        CASE ReadStatement:
            emit(SIO, 0, 2)  // Read
            symbol = symbol_table.lookup(stmt.name)
            emit(STO, current_level - symbol.level, symbol.offset)

        CASE WriteStatement:
            gen_expression(stmt.expr)
            emit(SIO, 0, 1)  // Write
END PROCEDURE
```

---

## Sample Test Cases

### Test Case 1: Main Example (samples/1.pl-0)

**Input:**

```pl0
/* An example PL/0 program */
const m = 7, n = 85;
var i,x,y,z,q,r;
procedure mult;
  var a, b;
  begin
     a := x;  b := y; z := 0;
     while b > 0 do
     begin
        if odd x then z := z+a;
           a := 2*a;
           b := b/2;
     end
  end;
begin
  x := m;
  y := n;
  call mult;
end.
```

**Lexer Output (partial):**

```
Token Type               Lexeme
        28                const
         2                    m
         9                    =
         3                    7
        17                    ,
         2                    n
         9                    =
         3                   85
        18                    ;
        ...
```

**Generated P-Code:**

```
   0: JMP 0 1
   1: JMP 0 31
   2: JMP 0 3
   3: INT 0 5
   4: LOD 1 4
   5: STO 0 3
   ...
  36: CAL 0 2
  37: OPR 0 0
```

### Test Case 2: Simple Program (samples/2-simple.pl-0)

**Input:**

```pl0
var x, y;
begin
  x := 5;
  y := x + 3;
  write y
end.
```

**Expected Output:** Compiles successfully, generates P-code for variable assignment and arithmetic.

### Test Case 3: Name Too Long Error (samples/3-error-name.pl-0)

**Input:**

```pl0
var verylongvariablename;
begin
  verylongvariablename := 1
end.
```

**Expected Output:**

```
Error: NAME_TOO_LONG at line 1, column 5
```

### Test Case 4: Number Too Long Error (samples/4-error-number.pl-0)

**Input:**

```pl0
var x;
begin
  x := 123456
end.
```

**Expected Output:**

```
Error: NUM_TOO_LONG at line 3, column 8
```

---

## Tool Selection Rationale

### Why Rust?

We chose **Rust** as the implementation language for the following reasons:

1. **Memory Safety**: Rust's ownership system prevents common bugs like null pointer dereferences, buffer overflows, and use-after-free errors at compile time.

2. **Performance**: Rust compiles to native code with performance comparable to C/C++, making it suitable for compiler implementation.

3. **Pattern Matching**: Rust's powerful `match` expressions are ideal for implementing recursive descent parsers and AST traversal.

4. **Algebraic Data Types**: Rust's `enum` types with associated data perfectly model AST nodes and token types.

5. **Error Handling**: Rust's `Result` type provides explicit error handling without exceptions, making error propagation clear and predictable.

6. **No Runtime Dependencies**: The compiled binary has no external dependencies, making distribution simple.

7. **Modern Tooling**: Cargo provides excellent package management, building, and testing infrastructure.

### Why No External Libraries?

The compiler is implemented using only Rust's standard library to:

- Minimize dependencies and potential version conflicts
- Demonstrate understanding of compiler construction fundamentals
- Ensure portability across different systems
- Keep the codebase simple and educational

---

## Development Progress Summary

### Phase 1: Lexical Analysis (Scanner)

- ✅ Implemented token recognition for all 33 token types
- ✅ Implemented comment handling (`/* ... */`)
- ✅ Implemented whitespace handling
- ✅ Implemented error detection (name too long, number too long, invalid symbol)
- ✅ Implemented line and column tracking for error reporting

### Phase 2: Syntax Analysis (Parser)

- ✅ Implemented recursive descent parser following EBNF grammar
- ✅ Implemented AST construction for all language constructs
- ✅ Implemented syntax error reporting with location information
- ✅ Implemented all statement types (assign, call, begin/end, if/then/else, while/do, read, write)

### Phase 3: Code Generation

- ✅ Implemented symbol table for tracking identifiers
- ✅ Implemented P-machine instruction emission
- ✅ Implemented code generation for all AST node types
- ✅ Implemented backpatching for forward jumps
- ✅ Implemented proper scope handling for nested procedures

### Compiler Driver

- ✅ Integrated all three phases into single executable
- ✅ Implemented command-line argument parsing
- ✅ Implemented output options for each compilation stage

---

## Authors

This PL/0 compiler was developed as an academic project.

## License

This project is provided for educational purposes.

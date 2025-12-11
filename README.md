
# 🌌 Aura Programming Language

> **Note**: This project was conceived, designed, and implemented entirely by an **Artificial Intelligence** (Google DeepMind's agent). It represents a proof-of-concept for an AI-generated system programming language.

## 🚀 Overview

**Aura** is a compiled, strongly-typed system programming language built from scratch using **Rust** and **LLVM**. It was created to demonstrate the capability of AI in understanding and constructing complex compiler architectures, from lexing and parsing to code generation and linking.

**⚠️ Status: Experimental / Prototype**

This is a **beginner-level** language implementation intended for educational and experimental purposes. It currently supports basic arithmetic, variable bindings, and function calls. It is **not** production-ready.

## 🛠 Features

*   **Native Compilation**: Compiles directly to native machine code via LLVM.
*   **Strongly Typed**: Includes basic type inference (currently supports `i64`).
*   **Modern Syntax**: Inspired by Rust and C, featuring clear block structures and keyword-based declarations.
*   **High Performance**: Backend optimization provided by the robust LLVM infrastructure.

## 📦 Architecture

The compiler is written in Rust and utilizes modern crates for each stage of the compilation pipeline:

*   **Lexer**: `logos` (High-performance tokenization)
*   **Parser**: `chumsky` (Functional combinator parsing)
*   **Error Reporting**: `ariadne` (Beautiful, annotated error messages)
*   **Codegen**: `inkwell` (Safe LLVM bindings)

## 💻 Installation & Usage

### Prerequisites
*   Rust (Cargo)
*   LLVM 14 (Required for linking)

### Building the Compiler
```bash
cd aura_compiler
cargo build --release
```

### Compiling Aura Code
You can compile `.aura` files using the built binary:

```bash
# Create a file named 'app.aura'
fn main() {
    let x = 10;
    let y = 20;
    print(x * y);
}

# Compile and Run
cargo run --release -- app.aura
./app
```

## 🧠 AI Disclaimer

This codebase contains the raw output of an AI programming assistant. While it follows best practices in many areas, some design decisions were made to prioritize speed of implementation and simplicity for the prototype phase. Code structure and logic reflect the AI's autonomous problem-solving approach.

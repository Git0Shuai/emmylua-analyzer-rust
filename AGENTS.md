# AGENTS.md

This file provides guidance to agentic coding assistants working in this repository.

## Build/Lint/Test Commands

```bash
# Build all crates
cargo build
cargo build --release

# Build specific crate
cargo build --release -p emmylua_ls
cargo build --release -p emmylua_check
cargo build --release -p emmylua_parser

# Run all tests
cargo test

# Run single test (TESTNAME can be partial match or full test name)
cargo test test_string
cargo test test_string_types

# Run tests for specific crate
cargo test -p emmylua_parser
cargo test -p emmylua_code_analysis

# Run test in specific file
cargo test -p emmylua_code_analysis -- semantic::infer::test

# Format code
cargo fmt --all

# Run linter (strict mode)
cargo clippy --workspace --all-targets --all-features -- -D warnings

# Check pre-commit hooks
pre-commit run --all

# Generate JSON schema (check if up-to-date)
cargo run --bin schema_json_gen
```

## Code Style Guidelines

### Error Handling
- **Production code**: Never use `unwrap()` or `panic()` - enforced via `#![cfg_attr(not(test), deny(...))]` in lib.rs
- Use `Result<LuaType, InferFailReason>` pattern for type inference failures
- Define explicit error enums (e.g., `InferFailReason`) with variants for each failure mode
- Use `?` operator with custom `check!` macro wrapper for better error messages: `check!(result, "context")`

### Imports & Module Organization
- Group imports: standard library → external crates → local workspace crates
- Use `use crate::` for intra-workspace imports
- Re-export commonly used types at module level with `pub use`
- Example order:
  ```rust
  use std::collections::HashSet;
  use emmylua_parser::{LuaAst, LuaExpr};
  use crate::{LuaDeclId, LuaType};
  ```

### Naming Conventions
- **Types/Enums**: `PascalCase` (e.g., `LuaType`, `InferFailReason`)
- **Functions/Methods**: `snake_case` (e.g., `infer_expr`, `get_file_id`)
- **Constants**: `SCREAMING_SNAKE_CASE` (rare, prefer consts at module level)
- **Private fields**: `snake_case` with underscore prefix for internal use
- **IDs**: `PascalCase` with `Id` suffix (e.g., `LuaDeclId`, `FileId`)
- **Type aliases**: `PascalCase` with descriptive meaning (e.g., `InferResult = Result<LuaType, InferFailReason>`)

### Type Definitions
- Prefer explicit enum types over magic strings/numbers
- Use `pub(crate)` for crate-private types, `pub` for public API
- Implement `Default` trait when appropriate
- Use `#[derive(Debug, Clone, PartialEq, Eq, Hash)]` for data types used in collections
- Use `Arc<T>` for shared ownership across the compilation pipeline (e.g., `Arc<Emmyrc>`)

### Structs & Pattern Matching
- Match on `enum` variants exhaustively with `match expr` (avoid `_` when possible)
- Use `if let Some(x)` for single-variant matches
- Use `matches!(value, Pattern)` for boolean checks
- Builder pattern acceptable for complex initialization

### Async & Concurrency
- Use `tokio` runtime with `#[tokio::main]` or `#[tokio::test]`
- Use `CancellationToken` from `tokio_util::sync` for cooperative cancellation
- Use `Arc<T>` + `Mutex<T>` or `Arc<RwLock<T>>` for shared mutable state
- Mark structs with `unsafe impl Send/Sync for Type` when safe (e.g., `EmmyLuaAnalysis`)

### Testing
- Use `googletest` crate with `#[gtest]` annotation (not standard `#[test]`)
- Prefer `assert_that!(x, eq(y))` over `assert_eq!` for better diffs
- Use `VirtualWorkspace` helper in `emmylua_code_analysis` for integration tests
- Co-locate tests in `mod test { }` blocks within source files
- Use `ProviderVirtualWorkspace` in `emmylua_ls` for LSP handler tests

### Documentation & Comments
- Keep comments concise - no doc comments for internal test functions
- Use `///` for public API documentation
- Use `//` for inline comments explaining complex logic
- Avoid emoji in code unless explicitly requested

### Clippy Configuration
- Custom thresholds in `.clippy.toml`: cognitive-complexity=50, type-complexity=150, too-many-arguments=12
- Many lints allowed in `Cargo.toml` for parser/compiler patterns (e.g., `module_inception`, `enum_variant_names`)
- These allowances are intentional for domain-specific patterns in AST and language server code

### Architecture Notes
- **Parser** (`emmylua_parser`): Error-tolerant, builds Rowan green trees
- **Analysis** (`emmylua_code_analysis`): `EmmyLuaAnalysis` is main entry point; use `update_file_by_uri()` for incremental changes
- **LSP** (`emmylua_ls`): Handler modules in `handlers/` directory; async runtime with cancellation support
- Always run `cargo test` and `cargo clippy` before committing changes
- Test LSP features locally: `cargo run -p emmylua_ls -- -c tcp --port 5007 --log-level debug`

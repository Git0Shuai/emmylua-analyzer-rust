# Change: Add global_as_fenv configuration for file environment isolation

## Why
Users need a way to isolate global variables in Lua modules to their file environment table instead of polluting the global namespace. This enables better module encapsulation and prevents naming conflicts, especially when working with third-party code or large codebases. The feature should be configurable per-file using glob patterns to allow selective isolation.

## What Changes
- Add `global_as_fenv: bool` configuration option to globally enable file environment isolation
- Add `global_as_fenv_exceptions: Vec<String>` configuration option to specify glob patterns for files that should not use file environment isolation
- Add `LuaDeclExtra::Fenv` and `LuaDeclExtra::GlobalFenv` declaration types for file environment declarations
- Add `LuaSemanticDeclId::FileEnv(file_id)` variant for file environment semantic IDs
- Modify compilation analyzer to create Fenv declarations for files when `global_as_fenv` is enabled and the file path does not match any exception pattern
- When `global_as_fenv` is enabled and a file has no return expressions, `module_info.export_type` is set to `LuaType::FileEnv(file_id)` representing the file environment table containing all fenv members
- Add type inference support for `LuaType::FileEnv` to enable member access, completion, and goto definition for file environment members
- **No parser changes needed** - feature is controlled purely through configuration and file path matching
- Feature is **disabled by default** and only activates when `global_as_fenv` is set to `true`

## Impact
- Affected specs: module-system, type-inference
- Affected code: compilation analyzer, type inference, LSP handlers (completion, goto definition, hover)
- New configuration:
  - `runtime.global_as_fenv: bool` - global switch to enable file environment isolation (default: `false`)
  - `runtime.global_as_fenv_exceptions: Vec<String>` - glob patterns for files that should NOT use file environment isolation
- New declaration types: `LuaDeclExtra::Fenv`, `LuaDeclExtra::GlobalFenv`
- Existing type: `LuaType::FileEnv(file_id)` is utilized for representing file environment tables
- Existing semantic ID: `LuaSemanticDeclId::FileEnv(file_id)` is utilized for file environment semantic references

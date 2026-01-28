## Context

The EmmyLua analyzer currently supports `require()` which loads Lua modules. When a module is loaded via `require()`, global variables in that module remain global across the entire workspace. This can lead to naming conflicts and makes it difficult to reason about code isolation.

Users need a way to isolate global variables in modules to their file environment table instead of polluting the global namespace. This feature should be configurable at the workspace level with fine-grained control over which files use isolation through glob patterns.

## Goals / Non-Goals

**Goals:**
- Provide `global_as_fenv` configuration option to globally enable file environment isolation for module globals
- Provide `global_as_fenv_exceptions` configuration option to specify glob patterns for files that should NOT use file environment isolation
- When enabled, top-level global declarations become file environment (fenv) declarations instead of global declarations
- Return module exports if defined, otherwise return the file environment table (`LuaType::FileEnv(file_id)`)
- Maintain backward compatibility - feature is disabled by default
- Enable LSP features (completion, goto definition, hover) to work with file environment members
- Support both `Fenv` and `GlobalFenv` declaration types (e.g., for framework-specific constructs like DefineClass)

**Non-Goals:**
- Changing the behavior of existing `require()` function
- Implementing runtime sandboxing (this is static analysis only)
- Adding new syntax kinds or special functions (no `IsolatedRequireCallExpr` or `SpecialFunction::IsolatedRequire`)
- Tracking require mode per-require-site (file-level tracking only)
- Enabling `global_as_fenv` by default without configuration

## Decisions

### 1. Configuration-Based Isolation

Use `global_as_fenv: bool` as a global switch to enable file environment isolation for all files in the workspace. Additionally, use `global_as_fenv_exceptions: Vec<String>` to specify glob patterns for files that should NOT use file environment isolation (their globals remain as global declarations).

**Rationale:** This approach is simpler than tracking require modes per call site and provides flexible, workspace-wide control. The glob pattern exceptions allow fine-grained control (e.g., excluding framework or library files that should remain global).

**Implementation Details:**
- Configuration is located in `runtime.global_as_fenv` and `runtime.global_as_fenv_exceptions`
- The `wax` crate is used for glob pattern matching in `AnalyzeContext::is_global_as_fenv_file()`
- Exception patterns are applied using wax::any() to match against multiple glob patterns
- Files matching any exception pattern retain `Global` declarations even when `global_as_fenv` is true

### 2. File-Level Declaration Strategy

When `global_as_fenv` is enabled for a file (i.e., it doesn't match any exception pattern), top-level global declarations use `LuaDeclExtra::Fenv` instead of `LuaDeclExtra::Global`. For certain constructs (like DefineClass/DefineEntity), `LuaDeclExtra::GlobalFenv` is used to indicate both global and file environment status.

**Rationale:** The codebase already has infrastructure for `Fenv` declarations. By checking file paths against glob patterns during analysis, we can determine which files should use file environment declarations without requiring parser changes.

**Trade-off:** All files in the workspace use the same isolation mode based on configuration and glob patterns. If a file is loaded both via `require()` and via `isolated_require()`-style functions, it will have consistent behavior (all globals are fenv if enabled). This simplification is acceptable for most use cases.

### 3. Return Value Semantics

When a file has no return expressions and `global_as_fenv` is enabled for that file, `module_info.export_type` is set to `LuaType::FileEnv(file_id)`, representing the file environment table containing all fenv members.

**Rationale:** This allows users to access the file environment table directly, enabling member access to all fenv declarations. The `LuaType::FileEnv` type is handled specially in type inference to provide completion and goto definition for fenv members.

**Implementation Details:**
- `analyze_chunk_return()` in `module.rs` checks `analyzer.is_global_as_fenv()` and sets `module_info.export_type = LuaType::FileEnv(file_id)` when file has no return expressions
- `module_info.semantic_id` is also set to `LuaSemanticDeclId::FileEnv(file_id)` to enable semantic references
- Type inference for `LuaIndexExpr` with `LuaType::FileEnv` prefix calls `infer_file_env_member()` to resolve member access
- Member finding for `LuaType::FileEnv` is implemented in `find_members_guard()` in `find_members.rs`

### 4. Declaration Types

Two new declaration extra types are introduced:
- `LuaDeclExtra::Fenv`: Pure file environment declaration (not globally accessible)
- `LuaDeclExtra::GlobalFenv`: Both global and file environment declaration (globally accessible and also part of file environment)

**Rationale:** Some framework constructs (like DefineClass in ECS frameworks) need to be both globally accessible for the framework's internal systems AND part of the file environment for module exports. The `GlobalFenv` type accommodates this dual nature.

**Implementation Details:**
- `Fenv` declarations are created for regular top-level global statements (assignments, functions) when `global_as_fenv` is enabled
- `GlobalFenv` declarations may be created for specific framework constructs (not yet implemented in this change)
- Both `Fenv` and `GlobalFenv` return `true` for `is_fenv()` method
- `GlobalFenv` declarations are also considered global (return `true` for `is_global()`)

### 5. Type Inference for File Environment

The type system supports `LuaType::FileEnv(file_id)` as a first-class type for representing file environment tables. This type is used in:
- Module export types when no explicit return exists and file uses fenv mode
- Member access via index expressions (`env.member`)
- Completion suggestions
- Goto definition references
- Hover information

**Rationale:** Treating file environment as a distinct type allows the type system to reason about file environment members uniformly with other types. It enables all LSP features to work seamlessly with file environment members.

**Implementation Details:**
- `infer_member_by_member_key()` in `infer_index/mod.rs` handles `LuaType::FileEnv` by calling `infer_file_env_member()`
- `infer_file_env_member()` searches the file's declaration tree for fenv declarations and returns their types
- `find_members_guard()` in `find_members.rs` handles `LuaType::FileEnv` by iterating through all fenv declarations and returning member info
- Both implementations check `decl.is_fenv()` to filter relevant declarations

## Risks / Trade-offs

### Risk 1: File-Level Tracking May Not Match Runtime Behavior

Since isolation is determined at file level based on configuration and glob patterns, it may not match runtime behavior if a file is loaded both with and without isolation (e.g., some code uses `require()` while other code uses a custom loader). This could lead to analysis not matching actual runtime behavior.

**Mitigation:** Document that isolation is file-level and depends on configuration. Users should ensure consistent usage patterns. For files that need different behaviors, use `global_as_fenv_exceptions` glob patterns to handle them appropriately.

### Risk 2: Increased Complexity in Type System

Adding `LuaType::FileEnv` and new declaration types (`Fenv`, `GlobalFenv`) increases complexity of the type system and requires updates to multiple components (compilation analyzer, type inference, LSP handlers).

**Mitigation:** Follow existing patterns carefully. Add comprehensive tests. Incrementally implement and validate each component. The implementation leverages existing infrastructure for file environments and declaration tracking.

### Risk 3: Backward Compatibility

Existing code that expects globals from modules to be globally accessible may break if `global_as_fenv` is enabled without proper exception patterns.

**Mitigation:** The feature is disabled by default (`global_as_fenv: false`) and requires explicit configuration. Documentation should clearly explain how to use the feature and how to configure exceptions for files that should remain global.

### Risk 4: Glob Pattern Matching Errors

Users may provide incorrect glob patterns in `global_as_fenv_exceptions`, leading to unexpected isolation behavior for files.

**Mitigation:** The `wax` crate is used for glob matching which provides good error messages. Consider adding validation to check if glob patterns are valid during configuration loading. Document how glob patterns work and provide examples.

## Migration Plan

### Implementation Steps
1. Add `global_as_fenv: bool` and `global_as_fenv_exceptions: Vec<String>` configuration options to `EmmyrcRuntime` (runtime.rs)
2. Add `LuaDeclExtra::Fenv` and `LuaDeclExtra::GlobalFenv` declaration variants to `LuaDeclExtra` enum (decl.rs)
3. Add `is_fenv()` method to `LuaDecl` for checking if a declaration is a file environment declaration
4. Implement `AnalyzeContext::is_global_as_fenv_file()` method to check if a file should use fenv mode based on configuration and glob patterns (mod.rs)
5. Add `global_as_fenv` field to `DeclAnalyzer` and `LuaAnalyzer` to track fenv mode per file (decl/mod.rs, lua/mod.rs)
6. Modify `analyze_assign_stat()` and `analyze_func_stat()` to create `Fenv` declarations when `global_as_fenv` is true (stats.rs)
7. Update `analyze_chunk_return()` to set `module_info.export_type = LuaType::FileEnv(file_id)` and `module_info.semantic_id = LuaSemanticDeclId::FileEnv(file_id)` when file has no return expressions and uses fenv mode (lua/module.rs)
8. Implement `infer_file_env_member()` to handle member access on `LuaType::FileEnv` type (semantic/infer/infer_index/mod.rs)
9. Update `find_members_guard()` to find members for `LuaType::FileEnv` type (semantic/member/find_members.rs)
10. Add tests for configuration, fenv declaration creation, and type inference with FileEnv type

### Rollback
If needed, can disable by setting `global_as_fenv: false` or removing the configuration entirely. Since this is an opt-in feature that doesn't modify existing `require()` behavior unless explicitly enabled, rollback is straightforward. No parser changes were made, so no need to revert syntax modifications.

## Open Questions

1. Should we support per-site tracking instead of per-file tracking in the future?
   - **Answer:** For initial implementation, use per-file tracking based on configuration and glob patterns. This is simpler and sufficient for most use cases. Per-site tracking could be considered in the future if there's a clear need.

2. Should we add a diagnostic warning if a file might be loaded both with and without isolation at runtime?
   - **Answer:** Not in initial implementation. The file-level tracking assumes consistent behavior. This could be added later if it becomes a common issue.

3. How should we handle circular dependencies when using file environment isolation?
   - **Answer:** Follow the same approach as existing `require()` for circular dependencies. The file environment isolation doesn't fundamentally change the circular dependency handling since it only affects how globals are declared, not how modules are loaded.

4. Should we support `GlobalFenv` declarations for framework-specific constructs?
   - **Answer:** The infrastructure is in place (`LuaDeclExtra::GlobalFenv`), but initial implementation only uses `Fenv`. `GlobalFenv` can be added in future changes for specific framework integration needs.

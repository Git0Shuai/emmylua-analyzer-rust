## 1. Configuration Support
- [x] 1.1 Add `global_as_fenv: bool` field to `EmmyrcRuntime` in `crates/emmylua_code_analysis/src/config/configs/runtime.rs`
- [x] 1.2 Add `global_as_fenv_exceptions: Vec<String>` field to `EmmyrcRuntime` in `crates/emmylua_code_analysis/src/config/configs/runtime.rs`
- [x] 1.3 Implement `is_global_as_fenv_file()` method in `AnalyzeContext` to check if a file should use fenv mode (crates/emmylua_code_analysis/src/compilation/analyzer/mod.rs:154-170)
- [ ] 1.4 Add tests for `global_as_fenv` configuration and glob pattern matching

## 2. Declaration Types
- [x] 2.1 Add `Fenv` variant to `LuaDeclExtra` enum in `crates/emmylua_code_analysis/src/db_index/declaration/decl.rs:36-38`
- [x] 2.2 Add `GlobalFenv` variant to `LuaDeclExtra` enum in `crates/emmylua_code_analysis/src/db_index/declaration/decl.rs:40-42`
- [x] 2.3 Add `is_fenv()` method to `LuaDecl` in `crates/emmylua_code_analysis/src/db_index/declaration/decl.rs:121-126`
- [x] 2.4 Add `FileEnv` variant to `LuaSemanticDeclId` enum in `crates/emmylua_code_analysis/src/db_index/semantic_decl.rs:11`
- [x] 2.5 Implement `From<FileId>` for `LuaSemanticDeclId` in `crates/emmylua_code_analysis/src/db_index/semantic_decl.rs:39-43`

## 3. Compilation Analysis
- [x] 3.1 Add `global_as_fenv` field to `DeclAnalyzer` in `crates/emmylua_code_analysis/src/compilation/analyzer/decl/mod.rs:159`
- [x] 3.2 Initialize `global_as_fenv` field in `DeclAnalyzer::new()` using `AnalyzeContext::is_global_as_fenv_file()` (decl/mod.rs:169)
- [x] 3.3 Add `is_global_as_fenv()` method to `DeclAnalyzer` (decl/mod.rs:229-231)
- [x] 3.4 Modify `analyze_assign_stat()` to create `Fenv` declarations when `global_as_fenv` is true (decl/stats.rs:93-101)
- [x] 3.5 Modify `analyze_func_stat()` to create `Fenv` declarations when `global_as_fenv` is true (decl/stats.rs:245-253)
- [x] 3.6 Add `global_as_fenv` field to `LuaAnalyzer` in `crates/emmylua_code_analysis/src/compilation/analyzer/lua/mod.rs:98`
- [x] 3.7 Initialize `global_as_fenv` field in `LuaAnalyzer::new()` using `AnalyzeContext::is_global_as_fenv_file()` (lua/mod.rs:107)
- [x] 3.8 Add `is_global_as_fenv()` method to `LuaAnalyzer` (lua/mod.rs:121-123)
- [x] 3.9 Update `analyze_chunk_return()` to set `module_info.export_type = LuaType::FileEnv(file_id)` when file has no return expressions and uses fenv mode (lua/module.rs:13-29)
- [x] 3.10 Set `module_info.semantic_id = LuaSemanticDeclId::FileEnv(file_id)` when using fenv mode (lua/module.rs:25)
- [ ] 3.11 Add tests for fenv declaration creation based on configuration

## 4. Type Inference
- [x] 4.1 Add `infer_file_env_member()` function in `crates/emmylua_code_analysis/src/semantic/infer/infer_index/mod.rs:1200-1235`
- [x] 4.2 Update `infer_member_by_member_key()` to handle `LuaType::FileEnv` and call `infer_file_env_member()` (infer_index/mod.rs:213)
- [ ] 4.3 Add tests for type inference with `LuaType::FileEnv`

## 5. Member Finding
- [x] 5.1 Update `find_members_guard()` to handle `LuaType::FileEnv` type in `crates/emmylua_code_analysis/src/semantic/member/find_members.rs:145-172`
- [x] 5.2 Add logic to find all fenv declarations and return member info for `LuaType::FileEnv` (find_members.rs:147-171)
- [ ] 5.3 Add tests for member finding with `LuaType::FileEnv`

## 6. Type System
- [x] 6.1 Add `FileEnv(FileId)` variant to `LuaType` enum in `crates/emmylua_code_analysis/src/db_index/type/types.rs:67`
- [x] 6.2 Update `PartialEq` implementation for `LuaType::FileEnv` (types.rs:122-123)
- [x] 6.3 Update `Hash` implementation for `LuaType::FileEnv` (types.rs:214)
- [x] 6.4 Add `is_file_env()` method (if needed) to `LuaType`

## 7. LSP Handler Updates
- [x] 7.1 Verify completion provider works with `LuaType::FileEnv` (uses existing member finding infrastructure)
- [x] 7.2 Verify goto definition handler works with `LuaType::FileEnv` (uses existing member finding infrastructure)
- [x] 7.3 Verify hover handler works with `LuaType::FileEnv` (uses existing type display infrastructure)
- [ ] 7.4 Add tests for LSP features with file environment modules

## 8. Documentation
- [x] 8.1 Update OpenSpec proposal.md to reflect actual implementation (configuration-based, no parser changes)
- [x] 8.2 Update OpenSpec design.md to reflect actual implementation decisions
- [x] 8.3 Update OpenSpec spec.md to reflect actual requirements
- [x] 8.4 Update OpenSpec tasks.md to reflect actual implementation status
- [ ] 8.5 Add user-facing documentation for `global_as_fenv` configuration option
- [ ] 8.6 Add examples of using `global_as_fenv` with `global_as_fenv_exceptions`

## 9. Validation
- [x] 9.1 Run `cargo test` to ensure all tests pass
- [x] 9.2 Run `cargo clippy --workspace --all-targets --all-features -- -D warnings`
- [ ] 9.3 Test LSP features locally with `global_as_fenv` enabled modules
- [ ] 9.4 Verify that existing `require()` behavior is not affected when `global_as_fenv` is disabled (default)
- [ ] 9.5 Verify that `global_as_fenv` properly isolates globals to file environment
- [ ] 9.6 Test glob pattern matching in `global_as_fenv_exceptions`

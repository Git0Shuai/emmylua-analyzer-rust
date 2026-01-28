## 1. Parser Layer

- [x] 1.1 Add `is_define_class()` helper to `LuaCallExpr` in `emmylua_parser/src/syntax/node/lua/expr.rs`
- [x] 1.2 Implement string-based detection for "DefineClass" function name

## 2. Declaration Analysis Phase

- [x] 2.1 Add `analyze_define_class_call()` function to `emmylua_code_analysis/src/compilation/analyzer/decl/exprs.rs`
- [x] 2.2 Extract class name from first string literal argument
- [x] 2.3 Extract base class expressions from remaining arguments
- [x] 2.4 Create `LuaTypeDecl` with `LuaDeclTypeKind::Class`
- [x] 2.5 Add type declaration to type index via `add_type_decl()`
- [x] 2.6 Create `LuaDecl` with `GlobalFenv` or `Global` based on `global_as_fenv` setting
- [x] 2.7 Bind class type to declaration using `bind_type()`
- [x] 2.8 Create `UnResolveDefineClass` for base class resolution
- [x] 2.9 Add `UnResolveDefineClass` to unresolve queue

## 3. Unresolve Phase

- [x] 3.1 Add `UnResolveDefineClass` struct to `emmylua_code_analysis/src/compilation/analyzer/unresolve/mod.rs`
- [x] 3.2 Add `DefineClass` variant to `UnResolve` enum
- [x] 3.3 Implement `try_resolve_define_class()` function in `unresolve/resolve.rs`
- [x] 3.4 Infer types from base class expressions using `infer_expr()`
- [x] 3.5 Call `add_super_type()` for each base class with resolved type
- [x] 3.6 Add `try_resolve_define_class` to unresolve pipeline handler

## 4. Type Inference Phase

- [x] 4.1 Create new file `emmylua_code_analysis/src/semantic/infer/infer_call/infer_define_class.rs`
- [x] 4.2 Implement `infer_define_class_call()` function
- [x] 4.3 Extract class name from first argument (string literal)
- [x] 4.4 Create `LuaTypeDeclId::global(class_name)` for class type
- [x] 4.5 Return `LuaType::Ref(type_decl_id)` as function result
- [x] 4.6 Add module declaration and exports in `infer_define_class.rs`
- [x] 4.7 Add DefineClass detection in `infer_call/mod.rs`
- [x] 4.8 Route DefineClass calls to `infer_define_class_call()`

## 5. Integration and Testing

- [x] 5.1 Run `cargo test` to ensure no regressions
- [x] 5.2 Run `cargo clippy --workspace` to check code quality
- [x] 5.3 Test single base class: `DefineClass("Player", Entity)`
- [x] 5.4 Test multiple base classes: `DefineClass("Player", Entity, Drawable)`
- [x] 5.5 Test no base class: `DefineClass("Player")`
- [x] 5.6 Test GlobalFenv mode: Verify `GlobalFenv` declaration created (covered by existing tests with default config)
- [x] 5.7 Test forward reference: `DefineClass("Child", Parent)` with Parent defined later
- [x] 5.8 Test name collision: DefineClass + `---@class` with same name
- [x] 5.9 Verify type inference returns correct `Ref` type
- [x] 5.10 Verify member resolution through inheritance works

## 6. Documentation

- [x] 6.1 Update code comments for DefineClass handling
- [x] 6.2 Verify no breaking changes for existing code

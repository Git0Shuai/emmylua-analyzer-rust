## Why

EmmyLua currently requires explicit `---@class` annotations to define classes, separating documentation from runtime code. This forces developers to maintain redundant type information when using runtime class systems that already define class structure programmatically. DefineClass() provides a concise way to declare classes that aligns with common Lua OOP frameworks (Unity-like ECS, game engines) while maintaining full type inference and IDE support.

## What Changes

- Add support for `DefineClass("ClassName", BaseClass...)` runtime class definition
- Transform DefineClass calls into equivalent `---@class ClassName: BaseClass` type declarations
- Create `GlobalFenv` or `Global` variable declarations for the class name (based on `global_as_fenv` setting)
- Support multiple base class inheritance via comma-separated arguments
- Return class type reference from DefineClass calls for method chaining
- Integrate with existing type system for member resolution through inheritance

## Capabilities

### New Capabilities
- `oop-runtime-class-define`: Runtime class definition support that bridges Lua OOP frameworks with EmmyLua's type system

### Modified Capabilities
- None (no existing spec-level behavior changes)

## Impact

**Affected Code**:
- `emmylua_parser/src/syntax/node/lua/expr.rs`: Add `is_define_class()` helper method to LuaCallExpr
- `emmylua_code_analysis/src/compilation/analyzer/decl/exprs.rs`: Add `analyze_define_class_call()` for declaration phase
- `emmylua_code_analysis/src/compilation/analyzer/decl/mod.rs`: Hook DefineClass detection in analysis loop
- `emmylua_code_analysis/src/compilation/analyzer/unresolve/mod.rs`: Add `UnResolveDefineClass` struct and enum variant
- `emmylua_code_analysis/src/compilation/analyzer/unresolve/resolve.rs`: Add `try_resolve_define_class()` for base class resolution
- `emmylua_code_analysis/src/semantic/infer/infer_call/mod.rs`: Add DefineClass detection and routing
- `emmylua_code_analysis/src/semantic/infer/infer_call/infer_define_class.rs` (new file): Type inference for DefineClass calls

**Affected Systems**:
- Declaration analysis pipeline: Now processes DefineClass calls alongside regular declarations
- Unresolve resolution: Deferred base class type resolution added
- Type inference: DefineClass returns proper class type reference
- Member resolution: Inherits existing mechanisms for class hierarchies

**No Breaking Changes**: This is additive functionality that doesn't affect existing code

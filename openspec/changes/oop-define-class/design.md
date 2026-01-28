## Context

EmmyLua's class system currently relies exclusively on `---@class` annotations. While this works well for documentation-heavy codebases, many Lua OOP frameworks (Unity ECS, game engines, enterprise frameworks) use runtime class definition functions like `DefineClass()` that already establish class hierarchies. Developers currently must duplicate this information with `---@class` annotations for type inference to work.

The existing codebase has robust support for:
- Type declarations via `---@class` tags (analyzed in `DocAnalysisPipeline`)
- Multiple inheritance via `: ParentA,ParentB` syntax
- Class hierarchies tracked in `type_index.supers` map
- Member resolution through inheritance chains
- Global/Fenv declarations with `global_as_fenv` mode

## Goals / Non-Goals

**Goals:**
- Enable runtime `DefineClass("ClassName", BaseClass...)` calls to define types
- Create proper `LuaTypeDecl` entries for runtime-defined classes
- Generate `GlobalFenv` or `Global` variable declarations respecting `global_as_fenv` setting
- Support multiple base class arguments (e.g., `DefineClass("Player", Entity, Drawable)`)
- Return correct class type reference from DefineClass for method chaining
- Integrate seamlessly with existing member resolution and inheritance mechanisms

**Non-Goals:**
- DefineClass-specific flags (like `partial`, `exact`, `constructor`) - these remain annotation-only
- Generic parameter support for DefineClass
- Inline field definition via third table argument
- Support for DefineComponent/DefineEntity/DefineSpace (deferred to future work)

## Decisions

### 1. Two-Phase Class Resolution

**Decision**: Split DefineClass processing into Declaration and Unresolve phases rather than resolving everything immediately.

**Rationale**:
- `DeclAnalyzer` runs before semantic analysis and cannot infer types from expressions
- Base classes may not be defined yet when `DefineClass("Child", Parent)` is encountered
- `UnResolveAnalysisPipeline` already handles deferred type resolution (e.g., `UnResolveDecl`, `UnResolveMember`)
- This pattern is proven by `UnResolveConstructor` which defers constructor attribute resolution

**Alternatives Considered**:
- **Immediate resolution**: Try to resolve base classes during decl phase. Rejected: Type inference not available.
- **Name-only resolution**: Only store base class names as strings. Rejected: Would lose type information needed for proper inheritance.
- **Post-declaration pass**: Add a new analysis phase. Rejected: Adds unnecessary complexity; unresolve phase is sufficient.

### 2. Return Type: LuaType::Ref(LuaTypeDeclId)

**Decision**: DefineClass calls return `LuaType::Ref(LuaTypeDeclId::global("ClassName"))`.

**Rationale**:
- Consistent with how existing `---@class` declarations are referenced
- Enables type inference for code like: `Player = DefineClass("Player"); Player.method()`
- `Ref` rather than `Def` is appropriate because the class was defined via function call (not doc annotation)
- Member resolution already handles `Ref` types through existing inheritance lookup

**Alternatives Considered**:
- **LuaType::Def**: Rejected: Def typically used for doc-defined types, Ref for runtime-defined.
- **LuaType::Table**: Rejected: Would lose class semantics and inheritance information.
- **Custom InstanceType**: Rejected: Unnecessary complexity; Ref already provides needed semantics.

### 3. Multiple Base Classes via Individual add_super_type Calls

**Decision**: Call `add_super_type()` once per base class argument rather than creating intersection type.

**Rationale**:
- Existing `---@class ClassName: ParentA,ParentB` syntax creates two separate super type entries
- This preserves type information for each base class individually
- Member resolution already iterates through all super types
- Consistent with current `analyze_class()` implementation in `type_def_tags.rs`

**Alternatives Considered**:
- **Single Intersection Type**: Create `LuaType::Intersection(LuaIntersectionType::new([...]))`. Rejected: Existing `type_index.supers` stores Vec<LuaType>, not single type.
- **Merged Base Class**: Combine all bases into one. Rejected: Would lose individual base class identity.

### 4. GlobalFenv vs Global Declaration Type

**Decision**: Use `LuaDeclExtra::GlobalFenv` when `global_as_fenv` is true, otherwise `LuaDeclExtra::Global`.

**Rationale**:
- Respects existing configuration for sandbox/module export modes
- `GlobalFenv` already defined in `LuaDeclExtra` enum with comment specifically mentioning DefineClass
- Maintains consistency with how `global_as_fenv` affects top-level assignments and functions
- Enables proper module exports when sandboxing is enabled

**Alternatives Considered**:
- **Always Global**: Rejected: Would break fenv export semantics.
- **Always GlobalFenv**: Rejected: Would leak module internals in non-fenv mode.
- **New Declaration Type**: Rejected: Unnecessary; existing types are sufficient.

### 5. Parser Helper: String-Based Detection

**Decision**: Add `is_define_class()` method to `LuaCallExpr` that checks if function name is "DefineClass".

**Rationale**:
- Consistent with existing `is_require()`, `is_setmetatable()`, `is_type()` helpers
- Simple string comparison is fast and sufficient
- No need to add new syntax kind to parser
- Keeps parser layer minimal; semantic analysis handles the logic

**Alternatives Considered**:
- **New SyntaxKind**: Add `DefineClassCallExpr`. Rejected: Parser changes unnecessary; runtime functions don't need special syntax.
- **Pattern Matching**: Match on function prefix patterns. Rejected: Overly complex; exact name match is simpler.

## Risks / Trade-offs

### Risk 1: Base Class Not Yet Defined
**Description**: When `DefineClass("Child", Parent)` is encountered, `Parent` may not be defined yet in the same file, leading to unresolved super type.

**Mitigation**:
- Unresolve phase loops until all types are resolved
- If base class truly doesn't exist, it will be silently ignored (current behavior)
- Type inference will return `Unknown` for unresolved bases, which is acceptable

**Trade-off**: Acceptable to have temporary unresolves; this is how the system already works with forward references.

### Risk 2: Name Collision with Doc Classes
**Description**: A class defined via `DefineClass("Player")` could conflict with `---@class Player` annotation in same file.

**Mitigation**:
- `add_type_decl()` already handles this by calling `merge_decl()` on existing type
- This is the same behavior as multiple `---@class` annotations with same name
- Both definitions will be merged into one `LuaTypeDecl`

**Trade-off**: Merging is correct behavior; allows partial class definitions via annotations and runtime.

### Risk 3: Member Resolution Through Multiple Base Classes
**Description**: Member lookup through multiple base classes could be slower or resolve ambiguities.

**Mitigation**:
- Existing member resolution already handles multiple inheritance via iteration through `super_types`
- No diamond inheritance complexity added (same mechanisms apply)
- Ambiguity resolution unchanged from current behavior

**Trade-off**: No additional risk; leveraging proven existing implementation.

### Risk 4: Type Inference for Base Class Expressions
**Description**: Base class arguments could be complex expressions (e.g., `DefineClass("Child", isServer and Server or Client)`).

**Mitigation**:
- `infer_expr()` in unresolve phase handles arbitrary expressions
- If base type resolves to intersection/union, store it directly
- If unknown, the super type will be unknown (acceptable)
- Type system already validates these cases

**Trade-off**: Supporting arbitrary expressions increases flexibility but adds complexity to error messages (acceptable).

## Migration Plan

No migration required. This is additive functionality that doesn't affect existing code.

### Rollback Strategy
Since this is additive, removing the feature simply involves:
1. Reverting code changes
2. Any `DefineClass()` calls will fall back to being treated as unknown function calls (no harm)
3. Existing `---@class` annotations continue to work unchanged

## Open Questions

None. All design decisions are clear and implementation approach is straightforward based on existing patterns.

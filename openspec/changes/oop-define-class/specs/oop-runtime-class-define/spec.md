## ADDED Requirements

### Requirement: DefineClass creates type declaration

The system SHALL recognize `DefineClass("ClassName", BaseClass...)` runtime function calls and create a corresponding type declaration equivalent to `---@class ClassName: BaseClass`.

#### Scenario: Single base class inheritance

- **WHEN** code calls `DefineClass("Player", Entity)`
- **THEN** system creates a `LuaTypeDecl` with name "Player" and `LuaDeclTypeKind::Class`
- **THEN** system adds Entity as a super type to Player
- **THEN** system creates a `LuaDecl` for "Player" with type `GlobalFenv` or `Global` based on `global_as_fenv` setting
- **THEN** DefineClass call returns `LuaType::Ref(LuaTypeDeclId::global("Player"))`

#### Scenario: Multiple base class inheritance

- **WHEN** code calls `DefineClass("Player", Entity, Drawable, Mover)`
- **THEN** system creates a `LuaTypeDecl` with name "Player" and `LuaDeclTypeKind::Class`
- **THEN** system adds Entity, Drawable, and Mover as separate super types to Player
- **THEN** system creates a `LuaDecl` for "Player" with appropriate declaration type
- **THEN** DefineClass call returns `LuaType::Ref(LuaTypeDeclId::global("Player"))`

#### Scenario: No base class inheritance

- **WHEN** code calls `DefineClass("Player")` with only class name
- **THEN** system creates a `LuaTypeDecl` with name "Player" and `LuaDeclTypeKind::Class`
- **THEN** system creates no super types for Player
- **THEN** system creates a `LuaDecl` for "Player" with appropriate declaration type
- **THEN** DefineClass call returns `LuaType::Ref(LuaTypeDeclId::global("Player"))`

#### Scenario: GlobalFenv mode enabled

- **WHEN** `global_as_fenv` configuration is enabled and code calls `DefineClass("Player")`
- **THEN** system creates `LuaDecl` for "Player" with `LuaDeclExtra::GlobalFenv`
- **THEN** class name is accessible as both global variable and fenv export

#### Scenario: Global mode (fenv disabled)

- **WHEN** `global_as_fenv` configuration is disabled and code calls `DefineClass("Player")`
- **THEN** system creates `LuaDecl` for "Player" with `LuaDeclExtra::Global`
- **THEN** class name is accessible as global variable only

#### Scenario: Forward reference to base class

- **WHEN** code calls `DefineClass("Child", Parent)` before Parent is defined in same file
- **THEN** system defers Parent type resolution to unresolve phase
- **THEN** system creates Child type declaration without super types initially
- **THEN** after unresolve phase completes, Parent type is added as super type to Child

#### Scenario: Invalid base class

- **WHEN** code calls `DefineClass("Child", UndefinedType)`
- **THEN** system defers type resolution to unresolve phase
- **THEN** system attempts to infer UndefinedType expression
- **THEN** if inference fails, no super type is added (not an error)

#### Scenario: Name collision with doc class

- **WHEN** code calls `DefineClass("Player")` in same file containing `---@class Player` annotation
- **THEN** system merges both definitions into single `LuaTypeDecl`
- **THEN** both DefineClass-specified and annotation-specified features are preserved

#### Scenario: Method definition using class reference

- **WHEN** DefineClass returns reference to Player class and code defines `function Player:move(x, y)`
- **THEN** DeclAnalyzer adds "move" as method to Player class
- **THEN** type system recognizes Player as valid class for member definitions
- **THEN** method resolution through inheritance works for Player members and inherited members

#### Scenario: Static field definition using class reference

- **WHEN** code defines `Player.MAX_SPEED = 100` after DefineClass call
- **THEN** DeclAnalyzer adds "MAX_SPEED" as field to Player class
- **THEN** type system recognizes MAX_SPEED as member of Player class

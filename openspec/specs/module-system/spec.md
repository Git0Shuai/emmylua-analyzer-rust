## ADDED Requirements

### Requirement: File environment isolation configuration

The system SHALL support configuration options to enable file environment isolation for module globals. When `global_as_fenv` configuration is enabled, top-level global variable declarations in matching files SHALL be scoped to the module's file environment table instead of the global namespace. The system SHALL support glob patterns in `global_as_fenv_exceptions` to exclude specific files from using file environment isolation. This feature SHALL be disabled by default and SHALL only activate when `global_as_fenv` is set to `true`.

#### Scenario: Enable file environment isolation for all files

- **GIVEN** configuration file with `global_as_fenv = true`
- **AND** a file `utils.lua` with global variable `M = {}` and `function M.foo() end`
- **WHEN** file `main.lua` calls `local utils = require("utils")`
- **THEN** the global `M` in `utils.lua` SHALL be created as a `Fenv` declaration (file environment)
- **AND** if `utils.lua` has no return expressions, the file environment table SHALL be returned by `require()`
- **AND** `utils.foo` SHALL be accessible from `main.lua` via the file environment table

#### Scenario: Exclude specific files from file environment isolation

- **GIVEN** configuration file with `global_as_fenv = true` and `global_as_fenv_exceptions = ["stdlib/**", "vendor/**"]`
- **AND** a file `stdlib/math.lua` with global variable `sqrt`
- **AND** a file `utils.lua` with global variable `M = {}`
- **WHEN** the files are analyzed
- **THEN** the global `sqrt` in `stdlib/math.lua` SHALL be created as a `Global` declaration (not fenv)
- **AND** the global `M` in `utils.lua` SHALL be created as a `Fenv` declaration

#### Scenario: Module returns exports when defined

- **GIVEN** configuration file with `global_as_fenv = true`
- **AND** a file `api.lua` with defined module exports via return statement
- **WHEN** file `main.lua` calls `local api = require("api")`
- **THEN** `require()` SHALL return the module export type
- **AND** global variables in `api.lua` SHALL be scoped to file environment

#### Scenario: Module returns file environment when no exports defined

- **GIVEN** configuration file with `global_as_fenv = true`
- **AND** a file `helpers.lua` with only global variable declarations (no export annotations or return statement)
- **WHEN** file `main.lua` calls `local helpers = require("helpers")`
- **THEN** `require()` SHALL return the file environment table (`LuaType::FileEnv(file_id)`)
- **AND** the file environment table SHALL contain all global variable declarations from `helpers.lua`

#### Scenario: Multiple files require same module

- **GIVEN** configuration file with `global_as_fenv = true`
- **AND** a file `common.lua` with global declarations
- **WHEN** file `a.lua` calls `require("common")`
- **AND** file `b.lua` calls `require("common")`
- **THEN** both files SHALL receive the same file environment table
- **AND** global declarations in `common.lua` SHALL NOT pollute the global namespace

#### Scenario: Behavior is consistent across require calls

- **GIVEN** configuration file with `global_as_fenv = true`
- **AND** a file `module.lua` with global variable `globalVar = 123`
- **WHEN** file `a.lua` calls `require("module")`
- **AND** file `b.lua` calls `require("module")`
- **THEN** in both `a.lua` and `b.lua`, `globalVar` SHALL NOT be accessible as a global variable
- **AND** in both `a.lua` and `b.lua`, `globalVar` SHALL only be accessible via the returned environment table

#### Scenario: Disable file environment isolation by default

- **GIVEN** default configuration with no `global_as_fenv` set (defaults to `false`)
- **AND** a file `module.lua` with global variable `M = {}`
- **WHEN** file `main.lua` calls `local m = require("module")`
- **THEN** the global `M` in `module.lua` SHALL be created as a `Global` declaration
- **AND** `M` SHALL be accessible as a global variable in `main.lua`

### Requirement: File environment declaration types

The system SHALL support two types of file environment declarations: `Fenv` (pure file environment) and `GlobalFenv` (both global and file environment). Top-level global declarations SHALL use `Fenv` when `global_as_fenv` is enabled and the file does not match any exception pattern. Framework-specific constructs MAY use `GlobalFenv` to be both globally accessible and part of the file environment.

#### Scenario: Fenv declaration for regular globals

- **GIVEN** configuration file with `global_as_fenv = true`
- **AND** a file with `local M = {}` at top level
- **WHEN** the file is analyzed
- **THEN** `M` SHALL be created as a `Fenv` declaration
- **AND** `M` SHALL NOT be globally accessible
- **AND** `M` SHALL be accessible via the file environment table

#### Scenario: GlobalFenv declaration for framework constructs

- **GIVEN** configuration file with `global_as_fenv = true`
- **AND** a file with `DefineClass("Player", { ... })` at top level (hypothetical framework function)
- **WHEN** the file is analyzed (assuming framework integration creates GlobalFenv declarations)
- **THEN** the class SHALL be created as a `GlobalFenv` declaration
- **AND** the class SHALL be globally accessible
- **AND** the class SHALL also be part of the file environment table

### Requirement: Type inference for file environment

The system SHALL support type inference for `LuaType::FileEnv(file_id)` to enable member access, completion, goto definition, and hover information for file environment members.

#### Scenario: Infer member type from file environment

- **GIVEN** configuration file with `global_as_fenv = true`
- **AND** a file `helpers.lua` with `function helpers.foo() end`
- **AND** file `main.lua` with `local helpers = require("helpers")` and `local x = helpers.foo`
- **WHEN** type inference analyzes the access to `helpers.foo`
- **THEN** the type of `x` SHALL be inferred as a function type
- **AND** the type information SHALL be derived from the `Fenv` declaration of `foo`

#### Scenario: Find members for file environment type

- **GIVEN** configuration file with `global_as_fenv = true`
- **AND** a file `utils.lua` with multiple global declarations: `M = {}`, `function bar() end`, `local constValue = 123`
- **WHEN** user requests completion on `utils.|`
- **THEN** completion suggestions SHALL include `M` and `bar`
- **AND** completion suggestions SHALL NOT include `constValue` (it's local, not fenv)

#### Scenario: Goto definition for file environment members

- **GIVEN** configuration file with `global_as_fenv = true`
- **AND** a file `utils.lua` with `function utils.foo() end`
- **AND** file `main.lua` with `local utils = require("utils")` and user invokes goto definition on `utils.foo`
- **WHEN** goto definition is executed
- **THEN** navigation SHALL lead to the function definition in `utils.lua`

#### Scenario: Hover information for file environment members

- **GIVEN** configuration file with `global_as_fenv = true`
- **AND** a file `utils.lua` with `---@return string function utils.foo() end`
- **AND** file `main.lua` with `local utils = require("utils")` and user hovers over `utils.foo`
- **WHEN** hover information is requested
- **THEN** hover information SHALL display the function signature and return type documentation

### Requirement: Glob pattern matching for exceptions

The system SHALL support glob patterns in `global_as_fenv_exceptions` configuration to exclude specific files or directories from file environment isolation. The system SHALL use the `wax` crate for glob pattern matching.

#### Scenario: Exclude directory using glob pattern

- **GIVEN** configuration file with `global_as_fenv = true` and `global_as_fenv_exceptions = ["vendor/**"]`
- **AND** a file `vendor/lib.lua` with global variable `libFunc`
- **WHEN** the file is analyzed
- **THEN** `libFunc` SHALL be created as a `Global` declaration (not fenv)

#### Scenario: Exclude multiple patterns

- **GIVEN** configuration file with `global_as_fenv = true` and `global_as_fenv_exceptions = ["stdlib/**", "**/*.config.lua"]`
- **AND** a file `stdlib/io.lua`
- **AND** a file `project/app.config.lua`
- **WHEN** the files are analyzed
- **THEN** globals in `stdlib/io.lua` SHALL be created as `Global` declarations
- **AND** globals in `project/app.config.lua` SHALL be created as `Global` declarations

#### Scenario: Wildcard patterns in exceptions

- **GIVEN** configuration file with `global_as_fenv = true` and `global_as_fenv_exceptions = ["test/**"]`
- **AND** a file `test/unit/test_a.lua`
- **AND** a file `test/integration/test_b.lua`
- **AND** a file `src/main.lua`
- **WHEN** the files are analyzed
- **THEN** globals in both test files SHALL be created as `Global` declarations
- **AND** globals in `src/main.lua` SHALL be created as `Fenv` declarations

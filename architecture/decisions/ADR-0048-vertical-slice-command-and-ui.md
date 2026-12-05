# ADR-0048: Exhaustive vertical slices, global keyboard router, and declarative UI

Date: 2026-12-05. Status: Accepted for the Rust target design.
Supersedes: [ADR-0009](ADR-0009-ui-and-selection.md).
Implementation evidence: M50 cutover (`#4266`, `#4268`, `#4270`, `#4273`).

Boundary: vertical command/feature contracts, global keyboard routing, command
bar REPL, global command search, and desktop UI presentation.
Owner: `oblikovati-command-core`, bounded-context slice modules,
`oblikovati-gui`, and `oblikovati-head`.

## Context

Under [ADR-0009](ADR-0009-ui-and-selection.md), command metadata fragmented
across seven static tables, keyboard dispatch split across `viewport`,
`head/src/owner_shortcuts.rs`, and `gui`, features landed in model/automation
while remaining disabled or missing in Ribbon, Marking Menus, Browser Edit,
and `commands.execute`, and `crates/gui` duplicated bespoke dialog boilerplate
for every Part feature.

## Decision

### Compile-time exhaustive vertical slices

- `oblikovati-command-core` defines `Surface<T> { Provided(T),
  NotApplicable(&'static str) }` and zero-default-method `FeatureSlice` /
  `CommandSlice` traits (no proc-macros).
- Every `SketchToolKind`, `SketchConstraintKind`, `PartFeatureKind`,
  `AssemblyFeatureKind`, and `DrawingToolKind` variant registers exhaustively,
  declaring `CommandDescriptor`, `BindableOperation`s, `CommandGrammar`
  (`commandLine.submit`), `PropertyPanelSpec`, `InteractiveTool`, wire handler,
  and recipe codec/evaluator.
- Every `Surface::NotApplicable(reason)` entry must match a reviewed entry in
  `architecture/allowed-not-applicable.toml`; placeholder `"todo"` bypasses
  fail `xtask archguard`.

### Unified command catalog and global search

- `CommandCatalog` is the single source of truth for Ribbon metadata,
  `ui.search` (`##command-search` Global Top-Bar Search), `commands.list`,
  `commands.execute`, `commands.create`, `commands.setState`, Quick Access
  Toolbar, Marking Menus, and Keyboard Customize dialogs.
- Canonical command IDs use `PascalCase.Dotted` (for example `Sketch.Line`,
  `Create.Extrude`, `Modify.Fillet`, `View.Home`).

### Scope-aware global keyboard router and command bar focus invariant

- Printable single-key shortcut chords (`A-Z`, `0-9`, symbols) MUST carry at
  least one modifier (`Shift`, `Ctrl`, or `Alt`). Bare single-letter shortcuts
  such as `"E"` or `"R"` are forbidden as shortcut chords and belong strictly
  as Command Bar Aliases (`alias: "E"`, `alias: "R"`).
- `BindableOperation` declares `BindingScope::Global`,
  `BindingScope::Environment(Environment)`, or
  `BindingScope::ActiveTool(CommandId)` with trigger mode (`PressOnce`,
  `HoldContinuous`, `Repeatable`). Disjoint scopes may reuse a modified chord;
  same-scope and `Global` collisions are rejected.
- `crates/viewport` emits raw normalized key events without hardcoded command
  translation. `KeyboardRouter` resolves every key event in exact precedence:
  1. Focused modal or panel text widget (Search Bar, dialog input, code editor).
  2. Active tool's focused in-canvas dimension input box (digits, expressions,
     `Tab`, `Enter`, `Backspace` take priority over Command Bar while placing
     geometry such as `Sketch.Line`).
  3. Active Ribbon KeyTips (`Alt` mode).
  4. Modified shortcut chords (`Shift`/`Ctrl`/`Alt` + key) or non-printable
     keys (`F1`-`F12`, `Escape`, `Delete`), resolved `ActiveTool` ->
     `Environment` -> `Global`.
  5. Unmodified printable keys always focus and seed the Command Bar
     (`BeginCommandTyping`).

### Headless command bar REPL and declarative GUI

- `CommandLine` in `oblikovati-command-core` serves both the docked bottom
  `"Command"` window and `commandLine.submit` with bounded severity-tagged
  scrollback (`Info`, `Echo`, `Prompt`, `Warning`, `Error`), autocomplete,
  Enter-to-repeat, Escape step-back/cancel + focus return, inline tokens, `@`
  relative coordinates, and quantities.
- `oblikovati-gui` renders Create and Edit Feature panels generically from
  `PropertyPanelSpec` (retaining registered `CustomViewId` views only for
  specialized editors such as Sketch Rich Text, Appearance/Theme Editors, and
  Model State Tables). Model Browser right-click and double-click both dispatch
  `edit_feature_tool(id)`.
- `DockableWindow::dockable_window` enforces active-tab restoration on close
  once for all dockable windows. `oblikovati-head` shrinks to a thin window +
  Vulkan + ImGui + AccessKit + `DisplayHost` composition loop (deleting
  `DesktopOwner`).

## Interfaces and invariants

- Retained from [ADR-0009](ADR-0009-ui-and-selection.md): Dear ImGui docking,
  single selection engine with visible highlights per selectable kind, custom
  script editor behavior ([ADR-0011](ADR-0011-scripting.md)), Blender XML
  semantic themes, role-masked SVG icons, bundled test fonts, platform-isolated
  OS input/clipboard/dialogs ([ADR-0026](ADR-0026-owned-native-keyboard-and-text.md),
  [ADR-0027](ADR-0027-owned-native-text-clipboard.md)), and separation of user
  feedback from JSON diagnostic logs.

## Alternatives and consequences

Proc-macros for vertical slices would hide registration logic behind opaque
code generation; standard Rust traits with exhaustive `match` keep compiler
diagnostics direct and readable. Requiring modifiers on printable chords frees
unmodified typing for instant Command Bar authoring everywhere.

## Legacy disposition

Supersedes [ADR-0009](ADR-0009-ui-and-selection.md) while retaining its
command-window, selection, theme, icon, and editor product requirements.

## Validation required

Headless tests in `crates/command-core` prove all five `KeyboardRouter`
precedence levels, chord modifier validation, `ui.search`, `commands.execute`,
and `commandLine.submit`. Vertical-slice completeness tests in `crates/sketch`
and `crates/part`, parameterized dock-close tests in `crates/gui`, and
black-box `crates/bdd` runs verify live desktop behavior.

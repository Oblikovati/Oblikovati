# ADR-0048: Vertical-slice command registration and UI separation

Date: 2026-12-05. Status: Accepted for the Rust target design.
Supersedes: [ADR-0009](ADR-0009-ui-and-selection.md).
Implementation evidence: M50 (`T01`, `T03`, `T09`–`T11`, umbrella `#4276`).

Boundary: vertical-slice feature registration, scoped keyboard routing, command-bar-first focus, selection, and Dear ImGui desktop UI separation.
Owner: `oblikovati-command-core`, `oblikovati-gui`, `oblikovati-viewport`, and `oblikovati-head`.

## Context

[ADR-0009](ADR-0009-ui-and-selection.md) defined the Dear ImGui desktop UI, shared Command Window, theme tokens, SVG role icons, and unified selection engine, while relying on horizontal wiring across 7 fragmented tables (`GuiShellAction`, `Keymap::desktop_defaults`, `default_aliases`, `command_ids::from_command_id`, `part_context_menu::MARKING_COMMANDS`, `sketch::marking_menu::COMMANDS`, and `ribbon_customization::COMMANDS`). Keyboard routing was split across `viewport`, `head`, and `gui`, and raw wire method literals risked drifting from `Oblikovati.API`.

## Decision

Establish a **Vertical-Slice Feature Registration** and **Scoped Keyboard Routing** spine in `oblikovati-command-core` (zero `imgui`, `vulkan`, or OS window dependencies) while preserving 100% of the existing Dear ImGui desktop UI (`crates/gui`), native OS windowing (`crates/viewport`), Vulkan/WebGPU rendering ([ADR-0008](ADR-0008-vulkan-renderer.md), [ADR-0043](ADR-0043-webassembly-webgpu-target.md)), custom Lua script editor ([ADR-0011](ADR-0011-scripting.md)), and semantic Blender XML themes:

1. **Compile-time exhaustive `FeatureSlice` / `CommandSlice` traits & `Surface<T>`:**
   - Define `pub enum Surface<T> { Provided(T), NotApplicable(&'static str) }`.
   - Every user-facing feature implements `FeatureSlice` (or `CommandSlice` for non-feature commands) with **no default methods**, explicitly supplying `command_descriptor()`, `bindable_operations()`, `command_bar_grammar()`, `ui_panel_spec()`, `start_tool()`, `wire_handler()`, `codec()`, and `evaluate()`.
   - `wire_handler()` binds typed wire DTO handlers directly to canonical `oblikovati_api::wire::METHOD_*` constants — never raw string-literal dispatch (`"foo.bar"`).
   - Every omitted surface must return `Surface::NotApplicable("exact-reason")` with an inline string literal whose full 4-tuple `(crate_name, slice, surface, reason)` is approved in `architecture/allowed-not-applicable.toml`.
2. **Scoped Keyboard Routing (`BindingScope`), Modifier Rule, and Command-Bar-First Focus:**
   - Features declare `BindableOperation` items under `BindingScope::ActiveTool(CommandId)`, `BindingScope::Environment(Environment)`, or `BindingScope::Global`.
   - **Encapsulated `ShortcutChord` & Mandatory Printable-Key Modifier Rule:** `ShortcutChord` keeps its fields private and is constructed only via `ShortcutChord::try_new(...)`. Any printable single-key shortcut (`A–Z`, `0–9`, punctuation) **must** include at least one of `Shift`, `Ctrl`, or `Alt`. Bare single-letter shortcuts (`"E"`, `"R"`, `"L"`, `"C"`) fail validation at registration (never swallowed via `.ok()`); single-letter mnemonics are Command Bar Aliases, not raw key chords.
   - **Deterministic 5-Level `KeyboardRouter` Precedence Chain:**
     1. Focused modal/panel text widget (Search Bar, dialog text field, script editor).
     2. Active tool's focused in-canvas dimension input box (digits, expressions, `Tab`, `Enter`, `Backspace` route to the dimension input box ahead of the Command Bar while placing geometry).
     3. Active Ribbon KeyTips sequence (`Alt` mode).
     4. Modified shortcut chords (`Shift` / `Ctrl` / `Alt` + key) or non-printable keys (`F1`–`F12`, `Escape`, `Delete`), resolved strictly in scope order: **`ActiveTool(CommandId) -> Environment(Environment) -> Global`**. Disjoint environments or active tools may reuse a modified chord; duplicates within one scope or collisions with `Global` fail registration.
     5. Unmodified printable keys (`a–z`, `0–9`, punctuation) when no modal widget or in-canvas dimension box is focused **always focus and seed the Command Bar (`BeginCommandTyping`)**.
   - `oblikovati-viewport` emits raw normalized key events into `KeyboardRouter` rather than hardcoding command translations (`Undo`/`Pan`/`Zoom`/`Orbit`).
3. **Strict presentation separation:**
   - `oblikovati-gui` retains Dear ImGui with docking, ribbons, browser, property editors, SVG role icon caching, and semantic themes, presenting view-models and dispatching `oblikovati-command-core` commands without importing CAD domain crates (`sketch`, `part`, `assembly`, `drawing`).
   - `oblikovati-viewport` owns Vulkan/WebGPU rendering, generation-aware pick-ID resolution, visible per-kind highlights, and native OS windowing (`X11`, `Wayland`, `Win32`, `macOS`, `WasmWindow`).
   - `oblikovati-head` remains the thin desktop binary assembling `oblikovati-workspace`, `oblikovati-gui`, `oblikovati-viewport`, `oblikovati-addin-host`, and `oblikovati-script`.

## Interfaces and invariants

- **Canonical wire constants only:** `xtask archguard` bans raw `"namespace.method"` wire dispatch literals (including inside macro tokens) in Bounded-Context crates, enforcing `oblikovati_api::wire::METHOD_*`.
- **Unbypassable 4-tuple `Surface::NotApplicable` verification:** `xtask archguard` validates `Surface::NotApplicable("...")` inside `impl FeatureSlice` / `impl CommandSlice` methods (and descriptor literals), rejects non-literal arguments, macro-hidden calls, `use ...::NotApplicable` escapes, and bare function-pointer `NotApplicable` paths, and verifies `(crate_name, slice, surface, reason)` against `architecture/allowed-not-applicable.toml`.
- **Single Command Window & selection authority:** Multi-letter command words, single-letter Command Bar Aliases (`L`, `E`, `R`, `C`), `METHOD_UI_SEARCH`, `METHOD_COMMAND_LINE_SUBMIT`, Escape cancel/focus rules, tool selection filters, and ambient filter restoration live in `oblikovati-command-core` and are shared by GUI, CLI, scripting, and automation.
- **Preserved native UI invariants:** Native keyboard/text input ([ADR-0026](ADR-0026-owned-native-keyboard-and-text.md)), clipboard ([ADR-0027](ADR-0027-owned-native-text-clipboard.md)), checked image reads ([ADR-0028](ADR-0028-checked-native-image-reads.md)), and placed dimension editing ([ADR-0039](ADR-0039-placed-dimension-value-editing.md)) stay intact through the migration.
- **Live GUI and windowing ratchets:** `xtask archguard` verifies live `imgui` usage in `crates/gui/src/` and live `martensite-vulkan`/`martensite-tkv3d`/native OS windowing usage in `crates/viewport/src/`.

## Alternatives and consequences

- **Replacing Dear ImGui or native OS windowing during architecture cutover:** Rejected because it destroys working desktop UI, breaks visual/BDD verification, and mixes UI redesign with structural refactoring.
- **Allowing bare printable-key shortcuts:** Rejected because unmodified single-key bindings steal typing from Command-Bar-First entry and collide with single-letter Command Bar Aliases (`L`, `E`, `R`, `C`).
- **Trade-off:** Registering every surface on `FeatureSlice` / `CommandSlice` adds upfront trait boilerplate, guaranteeing ribbon, command bar, shortcuts, context menus, Lua scripts, and wire API stay consistent by construction.

## Validation required

`T01` (`#4264`) enforces the 4-tuple allowlist AST check, raw wire literal ban, and live GUI/viewport ratchets in `xtask archguard`. `T03` (`#4266`) delivers `oblikovati-command-core` with private-field `ShortcutChord::try_new`, 5-level `KeyboardRouter`, and exhaustive `FeatureSlice` / `CommandSlice` traits; `T10` (`#4273`) migrates presentation edges without deleting any Dear ImGui or Vulkan capability.

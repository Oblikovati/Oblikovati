# ADR-0048: Vertical-slice command registration and UI separation

Date: 2026-12-05. Status: Accepted for the Rust target design.
Supersedes: [ADR-0009](ADR-0009-ui-and-selection.md).
Implementation evidence: M50 (`T01`, `T03`, `T09`–`T11`, umbrella `#4276`).

Boundary: vertical-slice feature registration, command surfaces, shortcuts, selection, and Dear ImGui desktop UI separation.
Owner: `oblikovati-command-core`, `oblikovati-gui`, `oblikovati-viewport`, and `oblikovati-head`.

## Context

[ADR-0009](ADR-0009-ui-and-selection.md) defined the Dear ImGui desktop UI, shared Command Window, theme tokens, SVG role icons, and unified selection engine, while relying on horizontal wiring across `automation`, `session`, `gui`, and `head`. Over time, feature surfaces drifted out of sync: commands existed on one surface (e.g., wire API or ribbon) while lacking command-bar words, shortcut chords, context-menu entries, or scripting exposure, and raw wire method string literals risked drifting from `Oblikovati.API`.

## Decision

Establish a **Vertical-Slice Feature Registration** contract in `oblikovati-command-core` while preserving 100% of the existing Dear ImGui desktop UI (`crates/gui`), native OS windowing (`crates/viewport`), Vulkan/WebGPU rendering ([ADR-0008](ADR-0008-vulkan-renderer.md), [ADR-0043](ADR-0043-webassembly-webgpu-target.md)), custom Lua script editor ([ADR-0011](ADR-0011-scripting.md)), and semantic Blender XML themes:

1. **Type-safe `FeatureSlice` contract:**
   - Every user-facing feature declares a single `FeatureSlice` descriptor owning all six interaction surfaces: `ribbon`, `command_bar`, `shortcut`, `context_menu`, `scripting`, and `api_wire`.
   - `FeatureSlice` binds typed wire DTO handlers, persistence codec hooks, and evaluator hooks directly to canonical `oblikovati_api::wire::METHOD_*` constants — never raw string-literal method dispatch (`"foo.bar"`).
   - Every omitted surface must declare `Surface::NotApplicable("exact-reason")` with an inline string literal (no indirect constants or variables) whose full 4-tuple `(crate_name, slice, surface, reason)` is explicitly approved in `architecture/allowed-not-applicable.toml`.
2. **Encapsulated `ShortcutChord` invariants:**
   - `ShortcutChord` keeps its key and modifier fields private and is constructible exclusively through a validating constructor (`ShortcutChord::try_new(...)`) that rejects empty, duplicate, or invalid modifier combinations.
   - Built-in default shortcuts must validate loudly at registration (failing tests/startup on invalid chords); silently discarding invalid chords with `.ok()` is forbidden.
3. **Strict presentation separation:**
   - `oblikovati-gui` retains Dear ImGui with docking, ribbons, browser, property editors, SVG role icon caching, and semantic themes, but presents view-models and dispatches `oblikovati-command-core` commands without importing CAD domain crates (`sketch`, `part`, `assembly`, `drawing`, `exchange`).
   - `oblikovati-viewport` owns Vulkan/WebGPU rendering, generation-aware pick-ID resolution, visible per-kind highlights, and native OS windowing (`X11`, `Wayland`, `Win32`, `macOS`, `WasmWindow`).
   - `oblikovati-head` remains the thin desktop binary assembling `oblikovati-workspace`, `oblikovati-gui`, `oblikovati-viewport`, `oblikovati-addin-host`, and `oblikovati-script`.

## Interfaces and invariants

- **Canonical wire constants only:** `xtask archguard` bans raw `"namespace.method"` wire dispatch literals in Bounded-Context crates, enforcing `oblikovati_api::wire::METHOD_*` constants everywhere.
- **4-tuple `Surface::NotApplicable` verification:** `xtask archguard` parses every `Surface::NotApplicable(...)` call via `syn`, rejects non-literal arguments, and validates `(crate_name, slice, surface, reason)` against `architecture/allowed-not-applicable.toml`.
- **Single Command Window & selection authority:** Multi-letter command words, alias resolution, Escape cancel/focus rules, tool selection filters, and ambient filter restoration remain headless behavior shared by GUI, CLI, scripting, and automation.
- **Preserved native UI invariants:** Native keyboard/text input ([ADR-0026](ADR-0026-owned-native-keyboard-and-text.md)), clipboard ([ADR-0027](ADR-0027-owned-native-text-clipboard.md)), checked image reads ([ADR-0028](ADR-0028-checked-native-image-reads.md)), and placed dimension editing ([ADR-0039](ADR-0039-placed-dimension-value-editing.md)) stay intact through the migration.
- **Live GUI and windowing ratchets:** `xtask archguard` verifies live `imgui` usage in `crates/gui/src/` and live `martensite-vulkan`/`martensite-tkv3d`/native OS windowing usage in `crates/viewport/src/`.

## Alternatives and consequences

- **Replacing Dear ImGui or native OS windowing during architecture cutover:** Rejected because it destroys working desktop UI, breaks visual/BDD verification, and mixes UI redesign with structural refactoring.
- **Flat allowlist of `NotApplicable` reason strings:** Rejected because a flat string set lets any slice launder an unrelated reason to skip surfaces.
- **Trade-off:** Registering all six surfaces per feature adds an upfront manifest step, ensuring ribbon, command bar, shortcuts, context menus, Lua scripts, and wire API stay consistent by construction.

## Validation required

`T01` (`#4264`) enforces the 4-tuple allowlist AST check, raw wire literal ban, and live GUI/viewport ratchets in `xtask archguard`. `T03` (`#4266`) delivers `oblikovati-command-core` with private-field `ShortcutChord::try_new` and typed `FeatureSlice` dispatch; `T10` (`#4273`) migrates presentation edges without deleting any Dear ImGui or Vulkan capability.

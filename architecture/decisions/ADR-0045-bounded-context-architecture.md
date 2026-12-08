# ADR-0045: Bounded-context workspace architecture

Date: 2026-12-05. Status: Accepted for the Rust target design.
Supersedes: [ADR-0001](ADR-0001-rust-application-architecture.md).
Implementation evidence: M50 (`T01`–`T12`, umbrella `#4276`).

Boundary: Cargo workspace crate decomposition, dependency DAG, public facades, and Strangler-Fig migration.
Owner: `oblikovati-rust`; API (`Oblikovati.API`) and kernel (`Martensite`) remain separate repositories.

## Context

The initial horizontal crate split (`model`, `persistence`, `martensite`, `session`, `automation`) concentrated unrelated CAD domains into large shared crates, exposing 1,983 `pub` items in `crates/model`, scattering features across 7–8 crates, and compiling ~800 Cucumber BDD files inside `crates/head --lib`.

At the same time, the existing workspace already implements production capabilities: Dear ImGui desktop UI (`crates/gui`), native X11/Wayland/Win32 and Vulkan/WebGPU viewport presentation (`crates/viewport`, `crates/head`), the nonlinear sketch constraint solver (`oblikovati-solve`), real Martensite planar-profile B-Rep modeling, `.opd` v2–v44 codecs, STEP/STL/OBJ/glTF exchange, 689+ wired `oblikovati_api::wire::METHOD_*` handlers, 44 `.opd`/`.obk` fixtures, and over 30,000 Cucumber step bindings. Any architectural cutover must preserve 100% of those capabilities with zero stub rewrites.

## Decision

Adopt a Bounded-Context Cargo workspace organized into four strict acyclic layers and execute the transition via a **Strangler-Fig migration** (`git mv` preserving history, strictly one branch and one PR per task `T01`–`T12`):

1. **Shared Foundation, Storage & Interaction Core:**
   - `oblikovati-foundation`: typed IDs (`DocumentId`, `FeatureId`, `BodyKey`, `FaceKey`, `EdgeKey`, `ReferenceKey`), quantities, units, diagnostics, base `Document` trait, and `EditHistory<D>` (depends on `oblikovati-api`, optionally `oblikovati-solve`).
   - `oblikovati-storage`: atomic native file writes, `DocumentFiles`, Corliss stream framing, and raw `.opd` `RawDocumentPackage` manifest + section map (`oblikovati-foundation`, `oblikovati-api`; zero CAD domain recipe knowledge).
   - `oblikovati-command-core`: compile-time exhaustive `FeatureSlice` / `CommandSlice` traits, `Surface<T>`, `CommandCatalog`, `KeyboardRouter`, `CommandLine` REPL, `InteractiveTool`, and `PropertyPanelSpec` (`oblikovati-api`, `oblikovati-foundation`; zero UI/viewport deps).
   - `oblikovati-parameters`: `ParameterSheet` Aggregate Root, expressions, units, fits, private `.opd` codec, and `Manage.Parameters` slice (`api`, `foundation`, `storage`, `command-core`; facade ceiling `<= 30` `pub` items).
   - `oblikovati-assets`: `AssetCatalog`, `DocumentAssets`, physical materials, appearances, color schemes, private `.opd` codec, and asset slices (`api`, `foundation`, `storage`, `command-core`; facade ceiling `<= 30` `pub` items).
2. **CAD Domain Bounded Contexts** (each owns its domain model, recipes, vertical feature slices, private `.opd` codecs, wire handlers, and direct Martensite Shared Kernel calls per [ADR-0047](ADR-0047-martensite-shared-kernel.md); facade ceiling `<= 40` `pub` items):
   - `oblikovati-sketch` (`api`, `foundation`, `storage`, `parameters`, `command-core`, `solve`, `martensite-*`)
   - `oblikovati-part` (`api`, `foundation`, `storage`, `assets`, `parameters`, `command-core`, `sketch`, `martensite-*`)
   - `oblikovati-assembly` (`api`, `foundation`, `storage`, `assets`, `parameters`, `command-core`, `sketch`, `part`, `martensite-*`)
   - `oblikovati-drawing` (`api`, `foundation`, `storage`, `assets`, `parameters`, `command-core`, `sketch`, `part`, `assembly`, `martensite-*`; transitional strangler flag retired in `T07` / `#4270`)
3. **Application Orchestrator:**
   - `oblikovati-workspace`: document lifecycle, transactions, generation-scoped recompute scheduling, command dispatch, and automation host wiring (`api`, `foundation`, `storage`, `assets`, `parameters`, `command-core`, `sketch`, `part`, `assembly`, `drawing`; zero `martensite-*` deps; see [ADR-0046](ADR-0046-workspace-and-part-evaluation.md)).
4. **Presentation, Hosts, and Three-Tier Testing:**
   - `oblikovati-viewport`: Vulkan/WebGPU rendering and native OS windowing (`foundation`, `api`, `martensite-*`; zero CAD domain crates once migrated).
   - `oblikovati-gui`: Dear ImGui desktop widgets and docking panels (`command-core`, `viewport`, `foundation`, `api`; zero CAD domain crates once migrated).
   - `oblikovati-head`: thin desktop host binary wiring `workspace`, `gui`, `viewport`, `addin-host`, `script`, `foundation`, `api`.
   - `oblikovati-bdd`: strict Tier-3 black-box Cucumber runner driving the desktop binary via native OS input, `AccessKit`, and `oblikovati-api` `Client` (`normal_deps = ["oblikovati-api"]`; zero white-box dependencies on internal crates).
   - `oblikovati-cli`, `oblikovati-addin-host`, `oblikovati-script`, `oblikovati-web`, `oblikovati-build`.

Legacy horizontal crates (`oblikovati-model`, `oblikovati-persistence`, `oblikovati-martensite`, `oblikovati-session`, `oblikovati-automation`) remain in place during `T01`–`T11` with explicit, monotonically shrinking strangler dependency ratchets and are deleted only in `T12` after every real module has been migrated and verified green.

## Interfaces and invariants

- **Fail-closed Cargo DAG (`xtask archguard`):** Every workspace crate must appear in the exhaustive allowlist with separate `Normal`, `Dev`, and `Build` dependency edges. Unknown workspace crates fail closed.
- **AST-enforced Bounded-Context facades:** Each Bounded-Context `src/lib.rs` is parsed with `syn`; unrestricted `pub mod`, `pub extern crate`, wildcard `pub use ...::*`, and unannotated macro invocations are forbidden, and total exported items are capped (`<= 30` for `parameters`/`assets`, `<= 40` for core CAD contexts).
- **Three-tier test separation & coverage isolation:** `#[path]` / `#[cfg_attr(..., path)]` / `include!` escapes from `src/` are banned in new crates (ratcheted to 0 on legacy crates by `T11`). Inline `#[cfg(test)] mod { ... }` bodies are forbidden inside Bounded-Context `src/` files so Tier-1 unit tests live in external submodules (`*_tests.rs` / `tests.rs`) excluded from production line coverage alongside `oblikovati-bdd`.
- **Anti-deletion capability ratchets:** `xtask archguard` fails if non-test wired `METHOD_*` constants, `syn`-parsed Cucumber step bindings, `.opd`/`.obk` fixture files, live `imgui` usage in `crates/gui`, or live `martensite-vulkan`/`martensite-tkv3d`/OS windowing usage in `crates/viewport` drop below baseline.
- **Clean dependency hygiene:** All new Bounded-Context crates set `unused_crate_dependencies = "deny"` and `unsafe_code = "forbid"`.

## Alternatives and consequences

- **Big-bang rewrite:** Rejected because replacing production crates with stubs destroys verified CAD behavior, loses git history, and breaks the BDD corpus.
- **Keeping the horizontal split:** Rejected because every new CAD feature requires synchronized edits across five horizontal crates and weakens ownership boundaries.
- **Trade-off:** Transitional strangler allowlists during `T01`–`T11` add modest bookkeeping, repaid by continuous green builds and full capability preservation on every PR.

## Validation required

`T01` (`#4264`) delivers the `syn`-based `xtask archguard` gate wired into `cargo xtask lint` and `cargo xtask gate`, adversarial bypass tests, coverage filter hardening, and capability ratchets. Each subsequent PR (`T02`–`T12`) must pass `xtask lint`, `xtask archguard`, `xtask docs`, standalone crate coverage (`> 80%`), and the real native/BDD test suites.

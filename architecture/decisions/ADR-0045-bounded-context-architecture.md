# ADR-0045: Bounded-context workspace architecture

Date: 2026-12-05. Status: Accepted for the Rust target design.
Supersedes: [ADR-0001](ADR-0001-rust-application-architecture.md).
Implementation evidence: M50 (`T01`–`T12`, umbrella `#4276`).

Boundary: Cargo workspace crate decomposition, dependency DAG, public facades, and Strangler-Fig migration.
Owner: `oblikovati-rust`; API (`Oblikovati.API`) and kernel (`Martensite`) remain separate repositories.

## Context

The initial horizontal crate split (`model`, `persistence`, `martensite`, `session`, `automation`) concentrated unrelated CAD domains into large shared crates, creating multi-crate edit amplification whenever a single feature changed and allowing cyclic coupling across presentation, persistence, and modeling concerns.

At the same time, the existing workspace already implements production capabilities: Dear ImGui desktop UI (`crates/gui`), native X11/Wayland/Win32 and Vulkan/WebGPU viewport presentation (`crates/viewport`, `crates/head`), the nonlinear sketch constraint solver (`oblikovati-solve`), real Martensite planar-profile B-Rep modeling, `.opd` v2–v44 codecs, STEP/STL/OBJ/glTF exchange, 695+ wired `oblikovati_api::wire::METHOD_*` handlers, and over 30,000 Cucumber step bindings. Any architectural cutover must preserve 100% of those capabilities with zero stub rewrites.

## Decision

Adopt a Bounded-Context Cargo workspace organized into four strict acyclic layers and execute the transition via a **Strangler-Fig migration** (`git mv` preserving history, strictly one branch and one PR per task `T01`–`T12`):

1. **Shared Foundation & Core Contracts:**
   - `oblikovati-foundation`: typed IDs, reference keys, units, tolerances, diagnostics, and shared error types.
   - `oblikovati-assets`: materials, appearances, themes, icons, and bundled resources.
   - `oblikovati-parameters`: parametric expressions, equations, tables, and unit conversions.
   - `oblikovati-command-core`: `FeatureSlice` metadata, encapsulated `ShortcutChord`, command bus, undo/redo primitives, and selection filters.
2. **CAD Domain Bounded Contexts** (each owns its domain model, recipes, vertical feature slices, persistence codecs, wire handlers, and direct Martensite Shared Kernel calls per [ADR-0047](ADR-0047-martensite-shared-kernel.md)):
   - `oblikovati-sketch` (consumes `oblikovati-solve` + `martensite-*`)
   - `oblikovati-part` (consumes `oblikovati-sketch`, `oblikovati-parameters`, `oblikovati-assets`, `oblikovati-command-core`, `oblikovati-foundation`, `martensite-*`)
   - `oblikovati-assembly` (consumes `oblikovati-part`, `oblikovati-sketch`, `oblikovati-parameters`, `oblikovati-assets`, `oblikovati-command-core`, `oblikovati-foundation`, `martensite-*`)
   - `oblikovati-drawing` (consumes `oblikovati-part`, `oblikovati-assembly`, `oblikovati-sketch`, `oblikovati-parameters`, `oblikovati-assets`, `oblikovati-command-core`, `oblikovati-foundation`, `martensite-*`)
   - `oblikovati-exchange` (STEP/STL/OBJ/glTF/SolidWorks/Inventor import & export via `martensite-*`, `bessemer`, `corliss`)
3. **Application Orchestrator:**
   - `oblikovati-workspace`: document lifecycle, transactions, generation-scoped recompute scheduling, command dispatch, and automation host wiring across all CAD contexts (see [ADR-0046](ADR-0046-workspace-and-part-evaluation.md)).
4. **Presentation, Hosts, and Tooling:**
   - `oblikovati-viewport`: Vulkan/WebGPU rendering and native OS windowing (`foundation`, `api`, `martensite-*`; zero CAD domain crates once migrated).
   - `oblikovati-gui`: Dear ImGui desktop widgets and docking panels (`command-core`, `viewport`, `assets`, `foundation`, `api`; zero CAD domain crates once migrated).
   - `oblikovati-head`: thin desktop host binary wiring `workspace`, `gui`, `viewport`, `addin-host`, `script`, `foundation`, `api`.
   - `oblikovati-cli`, `oblikovati-addin-host`, `oblikovati-script`, `oblikovati-web`, `oblikovati-bdd`, `oblikovati-build`.

Legacy horizontal crates (`oblikovati-model`, `oblikovati-persistence`, `oblikovati-martensite`, `oblikovati-session`, `oblikovati-automation`) remain in place during `T01`–`T11` with explicit, monotonically shrinking strangler dependency ratchets and are retired only in `T12` after every real module has been migrated and verified green.

## Interfaces and invariants

- **Fail-closed Cargo DAG (`xtask archguard`):** Every workspace crate must appear in the exhaustive allowlist with separate `Normal`, `Dev`, and `Build` dependency edges. Unknown workspace crates fail closed.
- **AST-enforced Bounded-Context facades:** Each Bounded-Context `src/lib.rs` is parsed with `syn`; unrestricted `pub mod` declarations and wildcard glob re-exports (`pub use foo::*;`) are forbidden, and total exported items are capped (`<= 40` items).
- **Zero hidden test-inclusion escapes:** `#[path = "..."]`, `#[cfg_attr(..., path = "...")]`, and `include!(...)` paths escaping `src/` are banned in all new crates and held to a monotonically decreasing per-crate ratchet on legacy crates until `T11`.
- **Per-crate coverage isolation:** Unit tests inside `src/` (`tests.rs`, `*_tests.rs`, `test_*.rs`, `tests/**`, `unit_tests/**`) and `oblikovati-bdd` are excluded from production library line-coverage aggregation so neither BDD nor in-tree test code can mask untested production code.
- **Anti-deletion capability ratchets:** `xtask archguard` fails if the count of wired `METHOD_*` wire constants, Cucumber step bindings, live `imgui` usage in `crates/gui`, or live `martensite-vulkan`/`martensite-tkv3d`/OS windowing usage in `crates/viewport` drops below the verified baseline.
- **Clean dependency hygiene:** All new Bounded-Context crates set `unused_crate_dependencies = "deny"` and `unsafe_code = "forbid"`.

## Alternatives and consequences

- **Big-bang rewrite:** Rejected because replacing production crates with stubs destroys verified CAD behavior, loses git history, and breaks the ~30,000-binding BDD corpus.
- **Keeping the horizontal split:** Rejected because every new CAD feature requires synchronized edits across five horizontal crates and weakens ownership boundaries.
- **Trade-off:** Maintaining temporary strangler allowlists during `T01`–`T11` adds modest transitional bookkeeping, repaid by continuous green builds and full capability preservation on every PR.

## Validation required

`T01` (`#4264`) delivers the `syn`-based `xtask archguard` gate, adversarial bypass test suite, coverage filter hardening, and capability ratchets. Each subsequent PR (`T02`–`T12`) must pass `xtask archguard`, `xtask docs`, clippy (`-D warnings`), standalone crate coverage (`> 80%`), and the real native/BDD test suites.

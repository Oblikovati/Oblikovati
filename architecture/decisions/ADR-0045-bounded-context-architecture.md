# ADR-0045: Bounded-context crates and three-tier testing

Date: 2026-12-05. Status: Accepted for the Rust target design.
Supersedes: [ADR-0001](ADR-0001-rust-application-architecture.md).
Implementation evidence: M50 cutover (`#4264`–`#4276`).

Boundary: application composition, crate boundaries, and test tiers.
Owner: `oblikovati-rust`; API (`oblikovati-api`) and kernel (`martensite-*`)
internals have separate owners.

## Context

The horizontal crate layout adopted under
[ADR-0001](ADR-0001-rust-application-architecture.md) (`model`, `persistence`,
`martensite`, `session`, `automation`, `gui`, `head`) scattered single CAD
domains across five to eight crates, exposed nearly two thousand `pub` items
from `crates/model`, and forced a fifteen-field all-`pub` `DocumentSnapshot`
struct. It also collapsed unit, integration, and Cucumber behavioural tests
into `--lib` via `#[path = "../tests/..."]` includes and compiled hundreds of
BDD files inside `oblikovati-head`.

## Decision

Organize `oblikovati-rust` into Domain-Driven Design (DDD) Bounded-Context
Cargo crates with narrow public facades, direct Shared Kernel usage of
Martensite, and strict three-tier test separation.

### Target crate DAG

- **Base contracts (headless, pure Rust):**
  - `oblikovati-foundation` (`crates/foundation`): typed IDs (`DocumentId`,
    `FeatureId`, `SketchId`, `SketchEntityId`, `OccurrenceId`, `ParameterId`),
    topology keys (`BodyKey`, `FaceKey`, `EdgeKey`, `VertexKey`, `ReferenceKey`),
    quantities, units, diagnostics, numerical solvers, `DocumentBase`,
    `foundation::Document`, and `EditHistory<D>`. Depends only on
    `oblikovati-api`.
  - `oblikovati-storage` (`crates/storage`): atomic file I/O, Corliss stream
    framing, and raw `.opd` envelopes with zero domain schema knowledge.
    Depends only on `oblikovati-foundation` and `oblikovati-api`.
  - `oblikovati-command-core` (`crates/command-core`): `FeatureSlice`,
    `Surface<T>`, `CommandDescriptor`, `CommandCatalog`, `BindableOperation`,
    `KeyboardRouter`, headless `CommandLine` REPL, `InteractiveTool`, and
    declarative `PropertyPanelSpec`. Depends only on `oblikovati-foundation`
    and `oblikovati-api`.
- **Bounded-Context crates (narrow `lib.rs` facades, private `.opd` codecs):**
  - `oblikovati-parameters` (`crates/parameters`): `ParameterSheet`,
    expressions, units, fits (`<= 30` `pub` items).
  - `oblikovati-assets` (`crates/assets`): `AssetCatalog`, `DocumentAssets`,
    materials, appearances, color schemes (`<= 30` `pub` items).
  - `oblikovati-sketch` (`crates/sketch`): `Sketch2D`, `Sketch3D`,
    `DocumentSketches`, vertical sketch tool slices (`<= 35` `pub` items).
  - `oblikovati-part` (`crates/part`): `PartDocument`, `PartFeatureGraph`,
    `PartEvaluationService`, vertical feature/datum slices (`<= 35` `pub` items).
  - `oblikovati-assembly` (`crates/assembly`): `AssemblyDocument`, occurrences,
    constraints, joints (`<= 30` `pub` items).
  - `oblikovati-drawing` (`crates/drawing`): `DrawingDocument`, sheets, exact
    HLR views, annotations, styles (`<= 30` `pub` items).
  - `oblikovati-workspace` (`crates/workspace`): `Workspace`, `OpenDocument`,
    `DomainEvent` bus, and unified `WorkspaceHost` (`<= 35` `pub` items).
- **Platform, UI, extensions, and delivery roots:**
  - `oblikovati-viewport` (`crates/viewport`), `oblikovati-gui` (`crates/gui`),
    `oblikovati-script` (`crates/script`), `oblikovati-addin-host`
    (`crates/addin-host`), `oblikovati-cli` (`crates/cli`), `oblikovati-head`
    (`crates/head`), `oblikovati-web` (`crates/web`), and `oblikovati-bdd`
    (`crates/bdd`, black-box Cucumber runner).

### Legacy crates scheduled for deletion

During the M50 cutover (`#4272`), delete these legacy horizontal crates once
their Bounded-Context replacements land—never leave parallel engines alive:

- `crates/model`
- `crates/persistence`
- `crates/martensite`
- `crates/session`
- `crates/automation`

### Three-tier Cargo test separation

1. **Tier 1 (Unit):** `crates/*/src/**/*_tests.rs` compiled with `--lib`,
   running in parallel with no windowing and zero `#[path = "../tests/..."]`
   includes.
2. **Tier 2 (Integration):** `crates/<ctx>/tests/*.rs` (`autotests = true`),
   black-box testing each crate's public facade, wire contract, and `.opd`
   round-trips in parallel.
3. **Tier 3 (Behavioural):** top-level `crates/bdd` (`publish = false`,
   `requires-display = true`), driving the compiled application strictly through
   native OS input, AccessKit, and the public `oblikovati-api` client across
   `application`, `sketch`, and `solid-model` areas.

Standalone per-crate `llvm-cov` coverage must exceed `80%` excluding
`crates/bdd`.

## Interfaces and invariants

- Retained from [ADR-0001](ADR-0001-rust-application-architecture.md):
  GPL-2.0-only application licensing, Apache-2.0 `oblikovati-api` boundary,
  zero Go-kernel or native OCCT production fallbacks, Rust ownership and typed
  errors, deterministic explicit registration with duplicate rejection, and
  audited unsafe boundaries only in platform/FFI/rendering crates.
- `xtask archguard` enforces the Bounded-Context Cargo DAG, zero `imgui` /
  `oblikovati-gui` imports in domain/workspace crates, zero `martensite-*`
  modeling imports in `oblikovati-gui` and `oblikovati-head`, facade export
  ceilings, zero `../tests/` includes in new crates (ratcheting to zero
  workspace-wide), and `architecture/allowed-not-applicable.toml`.

## Alternatives and consequences

Keeping horizontal crates with stricter lint rules would still require
cross-cutting edits across 5–8 crates per feature and wide `pub` internals.
A dedicated cutover branch (`arch/m50-bounded-context-cutover`) concentrates
refactoring churn once and yields compile-time architectural guarantees.

## Legacy disposition

Supersedes [ADR-0001](ADR-0001-rust-application-architecture.md) for Rust
workspace composition while preserving all legacy disposition notes recorded in
the [legacy map](legacy-map.md).

## Validation required

`cargo xtask archguard`, `cargo xtask lint`, and `cargo xtask gate` verify the
crate DAG, facade limits, zero `../tests/` includes, standalone `>80%`
per-crate coverage without `crates/bdd`, `<3%` duplication, `<500` line limits,
and black-box `crates/bdd` runs across all areas.

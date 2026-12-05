# ADR-0047: Martensite as a direct shared kernel

Date: 2026-12-05. Status: Accepted for the Rust target design.
Supersedes: [ADR-0007](ADR-0007-martensite-integration.md).
Implementation evidence: M50 (`T01`, `T05`–`T12`, umbrella `#4276`).

Boundary: consumption of Martensite geometry, topology, exchange, and rendering toolkits across Rust workspace crates.
Owner: CAD Bounded Contexts and `oblikovati-viewport`; kernel algorithms remain owned by `Oblikovati/Martensite`.

## Context

[ADR-0007](ADR-0007-martensite-integration.md) originally confined all `martensite-*` imports to `oblikovati-martensite` and `oblikovati-viewport`. In practice, forcing every sketch, solid, surface, assembly, drawing, and exchange feature through a single monolithic adapter crate turned `crates/martensite` into a bottleneck that mirrored every domain type and spawned fragmented evaluator traits and partial backend implementations across `crates/model`, `crates/martensite`, and `crates/session`.

At the same time, every numerical correctness rule established in `ADR-0007` remains essential: no private replacement geometry engine, no arbitrary bare tolerance epsilons, exact/filtered topological predicates, validated B-Rep outputs, and deterministic topology history.

## Decision

Promote the pinned released `martensite-*` crates to a **Shared Kernel** directly consumable by the four CAD Bounded Contexts plus the rendering boundary, while strictly forbidding `martensite-*` access everywhere else:

- **Allowed consumers of `martensite-*`:**
  - CAD Bounded Contexts: `oblikovati-sketch`, `oblikovati-part`, `oblikovati-assembly`, `oblikovati-drawing`.
  - Rendering boundary: `oblikovati-viewport` (`martensite-render-core`, `martensite-vulkan`, `martensite-webgpu`, `martensite-tkv3d`, `martensite-tkservice`, `martensite-tkmath`, `martensite-tkernel`).
  - Transitional strangler crate: `oblikovati-martensite` (retired in `T12`).
- **Forbidden consumers of `martensite-*` (enforced by AST + Cargo DAG in `xtask archguard`):**
  - `oblikovati-foundation`, `oblikovati-storage`, `oblikovati-assets`, `oblikovati-parameters`, `oblikovati-command-core`, `oblikovati-workspace`, `oblikovati-gui`, `oblikovati-head`, `oblikovati-cli`, `oblikovati-addin-host`, `oblikovati-script`, `oblikovati-solve`, `oblikovati-web`, `oblikovati-bdd`, `oblikovati-build`.

### Legacy crates and traits scheduled for deletion

Completing the Strangler-Fig migration (`T05`–`T12`) retires and deletes the following horizontal adapter crates, traits, and partial evaluator implementations once their real geometry behavior is moved via `git mv` into `oblikovati-sketch`, `oblikovati-part`, `oblikovati-assembly`, and `oblikovati-drawing`:

- **Legacy horizontal crates deleted in `T12`:** `crates/martensite` (`oblikovati-martensite`), `crates/model` (`oblikovati-model`), `crates/persistence` (`oblikovati-persistence`), `crates/session` (`oblikovati-session`), and `crates/automation` (`oblikovati-automation`).
- **Legacy evaluator traits and their 5 partial implementations deleted in `T06`–`T12`:**
  - `PartFeatureEvaluator` (`crates/model/src/feature/part/evaluator.rs`) and legacy `SketchPrismEvaluator` prism-evaluation adapter abstractions.
  - The 5 partial evaluator implementations split across the horizontal boundary: `CertifiedNamedSolidEvaluator` (`crates/martensite/src/prism/named/solid/evaluator.rs`), `NamedPrismEvaluator` and `CertifiedNamedPrismEvaluator` (`crates/martensite/src/prism/named/evaluate.rs`), `PrefixBackend` (`crates/model/src/feature/part/prefix_replay_backend.rs`), and the mock/partial surfacing evaluator shims (`FakeSurfacingBackend` / `UnifiedW1Backend` / `CarW1Backend` / `SurfacingTestBackend` in `crates/model/src/feature/`).

All numerical and kernel-ownership invariants from [ADR-0007](ADR-0007-martensite-integration.md) remain in full force:

1. **Single geometry authority:** Martensite is the only production B-Rep modeling and analytic geometry kernel. Missing OCCT or Go-kernel capabilities are tracked as issues in `Oblikovati/Martensite`, never reimplemented privately in application crates.
2. **No bare tolerance literals:** Application CAD crates must derive tolerances from named `oblikovati-foundation` resolution constants or Martensite's own precision policy. `xtask archguard` enforces an AST + macro-token ban on unnamed bare epsilon float literals (`<= 1e-5`) outside `const` declarations and `#[cfg(test)]` in Bounded-Context CAD crates.
3. **Analytic B-Rep first:** Containment, mass properties, section curves, exact drawing HLR, and persistent topology naming operate on analytic B-Rep topology, never display tessellation triangles.
4. **Validated outputs and history:** Every public modeling operation validates topology, geometry/topology consistency, and tolerance consistency, and propagates generated/modified/deleted history for [ADR-0021](ADR-0021-semantic-topology-reference-keys.md).
5. **No leaked kernel types on public facades:** Bounded-Context public facades expose domain types, typed IDs, and `oblikovati-api` contract values rather than raw `martensite-*` handles across context boundaries.

## Interfaces and invariants

- **Released pins only:** Every `martensite-*` dependency must resolve to the pinned Git/release revision in `release.toml` and `Cargo.lock`; local sibling paths and retired `rustycad-*` crate names are rejected.
- **No dead-dependency spoofing:** Crates pinning critical renderer toolkits (`martensite-vulkan`, `martensite-tkv3d`) must actively reference them in `src/` as verified by `xtask archguard`.
- **Full AST + macro inspection:** `xtask archguard` inspects `use` trees, `extern crate`, qualified type/value paths, and macro token streams across all forbidden crates so `martensite_tkbrep::foo()` or `vec![martensite_tkbrep::...]` is caught identically to `use martensite_tkbrep::...`.

## Alternatives and consequences

- **Retaining a single adapter crate and `PartFeatureEvaluator`:** Rejected because it duplicates domain state and forces cross-cutting edits on every vertical feature slice.
- **Opening `martensite-*` to the entire workspace:** Rejected because UI, storage, command-core, scripting, and workspace orchestration crates must remain decoupled from kernel types and compile independently.
- **Trade-off:** Domain crates depend directly on released `martensite-*` toolkits; `xtask archguard` prevents kernel type leakage across public facades and enforces numerical tolerance discipline.

## Validation required

`xtask archguard` enforces the `martensite-*` Cargo DAG allowlist, AST + macro-token import ban, dead-dependency usage check, and bare-epsilon literal ban starting in `T01` (`#4264`).

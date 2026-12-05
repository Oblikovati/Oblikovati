# ADR-0047: Martensite as first-party shared kernel

Date: 2026-12-05. Status: Accepted for the Rust target design.
Supersedes: [ADR-0007](ADR-0007-martensite-integration.md).
Implementation evidence: M50 cutover (`#4264`, `#4268`, `#4269`, `#4271`,
`#4272`); K01-K11 kernel gates remain tracked in
[martensite.md](../rust-port/martensite.md).

Boundary: CAD bounded-context integration with Martensite toolkits.
Owner: `oblikovati-sketch`, `oblikovati-part`, `oblikovati-assembly`,
`oblikovati-drawing`, and `oblikovati-viewport`; internal kernel algorithms
and kernel ADRs remain owned by `Oblikovati/Martensite`.

## Context

[ADR-0007](ADR-0007-martensite-integration.md) isolated all Martensite imports
inside a single horizontal `crates/martensite` adapter crate behind
model-owned traits (`PartFeatureEvaluator`, `SketchPrismEvaluator`). Because
Martensite is our own first-party Rust geometry kernel, that Anti-Corruption
Layer added boilerplate conversions, five partial trait implementations with
runtime `Unsupported` stubs, and artificial crate boundaries between recipes
and their geometric evaluation.

## Decision

Treat published `martensite-*` crates as a **Shared Kernel** imported directly
by the CAD Bounded Contexts and rendering viewport:

- Permitted direct importers of `martensite-*`:
  - `oblikovati-sketch` (`tkg2d`, `tkg3d`, `tkgeombase`, `tkgeomalgo`,
    `tkbrep`, `tktopalgo`, `tkbo` for curves, splines, regions, projections).
  - `oblikovati-part` (B-Rep solids/surfaces, booleans, fillets/chamfers,
    holes, shells, sweeps, lofts, NURBS surfacing, analytic mass properties,
    tessellation, semantic `ReferenceKey` provenance).
  - `oblikovati-assembly` (transforms, interference, cached/full component
    evaluation over immutable `EvaluatedPart` shapes).
  - `oblikovati-drawing` (`martensite-tkhlr` exact hidden-line projection over
    `EvaluatedPart` / `EvaluatedAssembly` shapes).
  - `oblikovati-viewport` (Vulkan rendering and display buffers per
    [ADR-0008](ADR-0008-vulkan-renderer.md)).
- Forbidden importers of `martensite-*`:
  - `oblikovati-foundation`, `oblikovati-storage`, `oblikovati-command-core`,
    `oblikovati-parameters`, `oblikovati-assets`, `oblikovati-workspace`,
    `oblikovati-gui`, `oblikovati-head`, `oblikovati-cli`, `oblikovati-script`,
    `oblikovati-addin-host`, and `oblikovati-bdd`.
- Every `martensite-*` dependency must remain a released pinned Git or registry
  source (`cargo_tree` enforces no sibling local path overrides in committed
  manifests).

### Legacy adapter scheduled for deletion

Delete `crates/martensite` (`oblikovati-martensite`) once its curve, region,
B-Rep, and provenance modules are absorbed into `oblikovati-sketch` (`#4268`)
and `oblikovati-part` (`#4269`, deleted in `#4272`).

## Interfaces and invariants

All numerical, geometric, validation, and licensing invariants from
[ADR-0007](ADR-0007-martensite-integration.md) remain in full force:

- One general pipeline per operation; unsupported cases return named declines
  before building invalid output. Never add Go-kernel fallbacks, native OCCT
  fallbacks, or silent tessellated modeling rescues.
- Exact or filtered predicates decide topology; metric tolerances never repair
  topology by moving geometry. Maintain explicit resolution policies, achieved
  tolerance caps, and transitive coincidence classes.
- Ordered validation (topology, geometry/topology consistency,
  self-intersection, tolerance consistency) gates every successful public
  operation. Invalid bodies are diagnostic content, never accepted solids.
- Preserve generated/modified/deleted history and semantic identity per
  [ADR-0005](ADR-0005-identity-and-references.md) and
  [ADR-0021](ADR-0021-semantic-topology-reference-keys.md). Healing runs
  explicitly on a copy with an identity remap.
- Tessellation is strictly downstream of analytic B-Rep data; mass properties,
  section curves, containment, and exact drawing HLR use analytic geometry.
- Kernel faces retain explicit parametric trim, pcurves, and orientation.
  Deterministic output uses total orders and verified arithmetic policies.
- Missing kernel capabilities remain tracked as `Oblikovati/Martensite` issues
  and linked from
  [martensite.md](../rust-port/martensite.md#required-extensions-from-the-go-kernel);
  never re-implement private geometry engines in application crates.

## Alternatives and consequences

Retaining `crates/martensite` as an adapter crate duplicated every domain
recipe struct and enabled partial evaluator stubs. Direct Shared Kernel usage
eliminates adapter indirection while `xtask archguard` keeps UI, head, and
base crates decoupled from kernel toolkits.

## Legacy disposition

Supersedes [ADR-0007](ADR-0007-martensite-integration.md) on crate placement
while retaining all legacy numerical and extension contracts mapped in
[legacy-map.md](legacy-map.md).

## Validation required

`xtask archguard` and `cargo_tree` verify the exact `martensite-*` importer
allowlist and pinned release sources. `crates/sketch`, `crates/part`,
`crates/assembly`, and `crates/drawing` integration tests validate shape
isolation, analytic properties, provenance, and exact HLR directly on
Martensite shapes.

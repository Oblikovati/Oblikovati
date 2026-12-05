# ADR-0046: Workspace coordinator and single part evaluation service

Date: 2026-12-05. Status: Accepted for the Rust target design.
Supersedes: [ADR-0004](ADR-0004-session-and-feature-evaluation.md).
Implementation evidence: M50 cutover (`#4265`, `#4269`, `#4271`, `#4272`).

Boundary: document aggregates, transactions, cross-document invalidation, and
part feature evaluation.
Owner: `oblikovati-foundation`, `oblikovati-part`, `oblikovati-assembly`,
`oblikovati-drawing`, and `oblikovati-workspace`.

## Context

Under [ADR-0004](ADR-0004-session-and-feature-evaluation.md), document and
session ownership split across `DocumentSession`, `FileWorkspace`, and the
50-field `DesktopOwner` god object; `FileHost` accumulated 15+ optional `with_*`
builders that caused CLI Lua scripts and desktop sessions to diverge; and
`PartFeatureEvaluator` fragmented into five partial implementations with
runtime `Unsupported` fallbacks and twelve independent replay callers.

## Decision

### Encapsulated aggregate roots and shared document history

- Every document kind (`PartDocument`, `AssemblyDocument`, `DrawingDocument`)
  composes `foundation::DocumentBase` and implements `foundation::Document`
  (`kind`, `base`, `base_mut`, `on_parameters_changed`, `encode_package`,
  `decode_package`).
- `foundation::EditHistory<D>` provides transactional snapshots, Undo/Redo, and
  generation tagging uniformly across all document kinds.
- `PartDocument` owns private `sketches`, `features: PartFeatureGraph`
  (retiring the legacy `work_geometry` / `WorkPlaneProgramRecipe` /
  `delete_datum` Rust names while keeping `.opd` YAML decoding backward
  compatible), `assets`, `model_states`, `design_views`, and `body_names`.
  All cross-field invariants (such as parameter updates propagating to
  `ModelStateMembers` and earliest dirty `FeatureId`) execute atomically inside
  aggregate methods.

### Single checkpointed part evaluation service

- `oblikovati-part` owns one complete `PartEvaluationService` backed directly
  by Martensite ([ADR-0047](ADR-0047-martensite-shared-kernel.md)),
  dispatching exhaustively over `PartFeatureKind` with zero default
  `Unsupported` trait methods.
- Clean feature checkpoints are keyed by `(generation, input_digest)` and
  replayed strictly from the earliest dirty feature through the end-of-part
  marker.
- Published `Arc<EvaluatedPart>` snapshots carry bodies, Martensite
  `CheckedShape`s, semantic `ReferenceKey` maps
  ([ADR-0021](ADR-0021-semantic-topology-reference-keys.md)), analytic mass
  properties ([ADR-0022](ADR-0022-analytic-body-properties.md),
  [ADR-0023](ADR-0023-analytic-part-aggregation.md)), and per-feature health
  diagnostics for zero-recompute consumption by Preview, Viewport, Drawing HLR,
  Assembly, and wire queries.

### Unified workspace coordinator and host

- `oblikovati-workspace` owns `DesignProject`, open `OpenDocument` sessions,
  `SelectionEngine`, user preferences, and a typed `DomainEvent` bus
  (`DocumentCommitted`, `SelectionChanged`, `CommandStarted`, `CommandEnded`).
- Cross-document propagation marks downstream `AssemblyDocument` and
  `DrawingDocument` instances dirty from immutable generation-stamped
  `Arc<EvaluatedPart>` / `Arc<EvaluatedAssembly>` snapshots.
- One complete `WorkspaceHost` implements `oblikovati_api::client::Caller` with
  zero optional modeling builders. `oblikovati-cli`, `oblikovati-script`,
  `oblikovati-addin-host`, and `oblikovati-head` execute identical headless
  wire methods (`oblikovati-head` adds only GPU capture `DisplayHost`).
- `OwnerDispatch` / `QueuedCaller` remains in `oblikovati-workspace` for
  thread-safe C-ABI add-in and script admission.

### Legacy traits and coordinators scheduled for deletion

- `PartFeatureEvaluator` and `SketchPrismEvaluator` optional-method traits
  (`#4269`).
- `FileWorkspace`, `FileHost` optional `with_*` builders, and `crates/session`
  + `crates/automation` (`#4272`).
- `DesktopOwner` and its `crates/head/src/owner_*.rs` extensions (`#4273`).

## Interfaces and invariants

- Retained from [ADR-0004](ADR-0004-session-and-feature-evaluation.md):
  single ordered commit owner per document, monotonic generation rejection of
  stale results, quarantined failed features without poisoning independent
  branches, one undo record per completed command, cancelled tools leave no
  committed edits, no unsafe `Send`/`Sync` shortcuts, and deadlock-free
  dispatch timeouts ([ADR-0002](ADR-0002-api-and-addin-host.md)).
- `AssemblyDocument` and `DrawingDocument` never mutate `PartDocument`
  internals; they read immutable generation-stamped snapshots.

## Alternatives and consequences

Maintaining separate headless and desktop host builders caused silent feature
divergence in Lua scripts and add-ins, while partial evaluator traits broke
drawing HLR views of filleted parts. Unifying evaluation in `oblikovati-part`
and coordination in `oblikovati-workspace` removes both failure classes.

## Legacy disposition

Supersedes [ADR-0004](ADR-0004-session-and-feature-evaluation.md) while
retaining its rollback/replay, reference input, and invalidation guarantees.

## Validation required

Replay-count tests in `crates/part`, filleted/revolved Base View HLR tests in
`crates/drawing`, identical `supported_methods()` parity tests across CLI, Lua,
C-ABI add-in, and `WorkspaceHost` in `crates/workspace`, and cross-document
parameter-edit + Undo/Redo propagation tests.

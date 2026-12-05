# ADR-0046: Workspace orchestration and part evaluation

Date: 2026-12-05. Status: Accepted for the Rust target design.
Supersedes: [ADR-0004](ADR-0004-session-and-feature-evaluation.md).
Implementation evidence: M50 (`T05`–`T09`, umbrella `#4276`).

Boundary: document transaction ownership, dependency invalidation, parametric feature evaluation, and result adoption.
Owner: `oblikovati-workspace` and `oblikovati-part` (with `oblikovati-storage`, `oblikovati-sketch`, `oblikovati-assembly`, and `oblikovati-drawing`).

## Context

[ADR-0004](ADR-0004-session-and-feature-evaluation.md) established single-owner transactions, immutable recipe snapshots, dirty-tail invalidation, and generation-scoped result adoption across the horizontal `session`, `model`, and `martensite` crates. Under the Bounded-Context split ([ADR-0045](ADR-0045-bounded-context-architecture.md)), orchestration responsibilities, raw container I/O (`oblikovati-storage`), and domain evaluation responsibilities must be separated cleanly without regressing any existing evaluation, persistence, or automation behavior.

## Decision

Split session orchestration from domain evaluation across two clear owners:

1. **`oblikovati-workspace` (Application Orchestrator):**
   - Owns open documents, active-document focus, transactions, undo/redo stacks (`EditHistory<D>` from `oblikovati-foundation`), generation counters, cross-document dependency resolution, cycle detection, and deterministic command/wire dispatch.
   - Dispatches every GUI, CLI, Lua script, add-in, and MCP/JSON-RPC request through the same `CommandCatalog` / command bus and `oblikovati_api::wire::METHOD_*` registry ([ADR-0048](ADR-0048-vertical-slice-command-and-ui.md)).
   - Adopts worker evaluation results only when document identity and monotonic evaluation generation still match; superseded edits, undo/redo, or document close discard stale results.
2. **`oblikovati-part` (Part Bounded Context Evaluator):**
   - Owns part feature recipes, dirty-tail invalidation footprints, end-of-part replay, real Martensite planar-profile B-Rep construction ([ADR-0041](ADR-0041-kernel-profile-extrusion.md)), analytic mass/volume properties ([ADR-0022](ADR-0022-analytic-body-properties.md), [ADR-0023](ADR-0023-analytic-part-aggregation.md)), and semantic topology naming ([ADR-0021](ADR-0021-semantic-topology-reference-keys.md)).
   - Evaluates an immutable part recipe snapshot directly against the Martensite Shared Kernel ([ADR-0047](ADR-0047-martensite-shared-kernel.md)) and returns validated bodies, provenance, diagnostics, achieved tolerances, and presentation snapshots.
   - Owns private versioned `.opd` part section codecs built atop `oblikovati-storage::RawDocumentPackage` (preserving full compatibility across all existing v2–v44+ fixtures), plus STEP/STL/OBJ/glTF/SolidWorks/Inventor part exchange ([ADR-0040](ADR-0040-first-class-cad-document-formats.md)).

Sibling domain evaluators (`oblikovati-sketch`, `oblikovati-assembly`, `oblikovati-drawing`) follow the identical immutable-snapshot pattern and own their private `.opd` section codecs atop `oblikovati-storage`.

## Interfaces and invariants

- **Single mutation path:** Model mutation belongs exclusively to workspace commands; UI widgets (`oblikovati-gui`), viewport rendering (`oblikovati-viewport`), and background evaluators never mutate live document state directly.
- **No unsafe thread-sharing shortcuts:** Martensite shape isolation relies on owned deep copies or isolated evaluation owners, never `unsafe impl Send/Sync`.
- **Quarantined failures:** A failing feature reports its faulty entity and quarantines downstream dependents while healthy independent branches continue; invalid partial geometry is diagnostic only, never an adopted valid solid.
- **Assembly occurrence isolation:** Assembly features evaluate participant occurrences without mutating shared source parts; references are qualified by persistent occurrence identity, never collection index.
- **Backward-compatible document persistence:** Migrating `.opd`/`.obk` codecs into their owning Bounded Contexts via `git mv` must preserve round-trip compatibility for all existing versioned fixtures (`>= 44` tracked `.opd`/`.obk` files).
- **Transaction atomicity:** One completed command produces one undo record and deterministic event ordering; cancelled interactive previews leave zero committed mutations.

## Alternatives and consequences

- **Keeping an untyped adapter trait between `model` and `martensite`:** Rejected because `PartFeatureEvaluator` duplicated DTOs across three crates without hiding Martensite semantics from CAD feature logic.
- **Embedding session/workspace state inside `oblikovati-part`:** Rejected because cross-document assembly links, multi-document tabs, and global undo/redo belong to `oblikovati-workspace`.
- **Trade-off:** `oblikovati-workspace` depends on all CAD domain contexts as the single composition root for headless execution, while keeping `oblikovati-gui`, `oblikovati-viewport`, and `oblikovati-bdd` completely free of domain crate dependencies.

## Validation required

Migrated `oblikovati-part` (`T06`), `oblikovati-assembly` (`T07`), `oblikovati-drawing` (`T07`/`T08`), and `oblikovati-workspace` (`T09`) must pass all existing edit/abort/undo/redo, dirty-tail invalidation, stale-generation rejection, `.opd` round-trip, and native BDD suites with zero deleted capabilities.

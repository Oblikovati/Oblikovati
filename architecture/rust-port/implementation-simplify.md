# Part Simplify Implementation Evidence

## Scope

End-to-end Rust port implementation of the canonical **3D Model > Simplification > Simplify**
command (`MCAD-Scenarios/features/solid-model/simplify/simplify.feature`, Refs #3918) on branch
`feat/modify-simplify`.

## Architecture & Persisted Schema

- **Persisted Recipe (`oblikovati-model`):**
  - `SimplifyRecipe` and `SimplifyDefinition` in `crates/model/src/feature/simplify.rs`,
    stored at **Program version 86** (`MAX_PROGRAM_VERSION = 86`) and **Source version 76**.
  - Covers presets (`Least Detail`, `Moderate Detail`, `Most Detail`, `No Simplification`,
    `Custom`), body selection mode (`Exclude` / `Include`), size-based exclusion
    (`exclude_by_size`, `max_diagonal_cm`), envelope replacement (`None`, `All in One Envelope`,
    `Each Top-Level Component`, `Selected Bodies`) with analytic geometry types
    (`Orthogonal Bounding Box`, `Oriented Minimum Bounding Box`,
    `Oriented Minimum Bounding Cylinder`), feature removal categories (`Hole`, `Fillet`, `Chamfer`,
    `Pocket`, `Emboss`, `Tunnel`) with range thresholds, and advanced properties
    (`fill_internal_voids`, `remove_internal_bodies`).
  - `PartFeatureEvaluation::evaluate_simplify` (`crates/model/src/feature/part/simplify_evaluation.rs`)
    and `BodyLineageIndex::replace_many` (`crates/model/src/feature/part/body_lineage.rs`)
    handle deterministic multi-body exclusion and envelope replacement.
- **Martensite Geometry (`oblikovati-martensite`):**
  - `NamedSolid::bounding_box` and `NamedSolid::bounding_diagonal` compute exact analytic AABBs
    via `BRepBndLib::add_optimal`.
  - `CertifiedNamedSolidEvaluator::evaluate_named_simplify_envelope`
    (`crates/martensite/src/prism/named/solid/simplify_evaluation.rs`) builds real B-rep box
    envelopes (`BRepPrimAPIMakeBox` + `BRepBuilderAPITransform`) and minimum-volume principal-axis
    cylinder envelopes (`BRepPrimAPIMakeCylinder::with_axes`), named via
    `BlendNamedTopology::from_simplify_envelope`.
- **Automation (`oblikovati-automation`):**
  - `SimplifyInputs`, `PreparedSimplify`, `build_simplify_definition`,
    `prepare_simplify_definition` (`Simplify1`, `Simplify2`, ...), and `replace_simplify`
    in `crates/automation/src/simplify.rs`.
- **GUI & Desktop Host (`oblikovati-gui`, `oblikovati-head`):**
  - Enabled `Simplify` on `RibbonPanel::PartSimplification` (`crates/gui/src/ribbon_panel_contents.rs`).
  - Added dockable `Simplify` Properties panel (`crates/gui/src/simplify_dialog/{mod,controls,types}.rs`)
    with Preset selector, Exclude/Include mode toggle and body selector, Exclude Bodies by size +
    Max. Diagonal, 4 Replace with Envelopes controls + Envelopes body selector with Clear (`X`) +
    Envelope Type selector, Remove Features rows with Range fields (`Max. Diameter`, `Max. Radius`,
    `Max. Distance`, `Max. Depth`, `Max. Height`), Advanced Properties checkboxes, and OK/Cancel.
  - Wired `DesktopOwner` viewport body picking, pre-Simplify analytic bounding-diagonal summary,
    live B-rep preview (hiding excluded bodies and rendering box/cylinder envelopes), Model Browser
    Edit Feature hydration, and Undo/Redo (`crates/head/src/owner_simplify.rs`,
    `crates/head/src/owner_simplify_seed.rs`).

## Verification Results

- `cargo test --locked -p oblikovati-model --lib simplify`: **1 passed, 0 failed**.
- `cargo test --locked -p oblikovati-persistence --test package_work_planes`: **10 passed, 0 failed**
  (boundary updated to `86`/`87`).
- `cargo test --locked -p oblikovati-martensite --test sketch_prism simplify_replay`:
  **1 passed, 0 failed** (verifies 6-planar-face box envelope exact volume, 3-face cylinder envelope,
  size-based exclusion, and manual body exclusion).
- `cargo test --locked -p oblikovati-gui --test dockable_window_guard`: **6 passed, 0 failed**.
- `cargo test --locked -p oblikovati-gui --test ribbon_click -- --test-threads=1`:
  **49 passed, 0 failed**.
- `cargo test --locked -p oblikovati-gui --lib -- --test-threads=1`: **all passed, 0 failed**
  (`icons/engine.rs` muted alpha assertion updated from `IconGlyph::Simplify` to `IconGlyph::Print`).
- Live native Wayland BDD (`OBK_BDD_AREA=solid-model OBK_BDD_FEATURE=simplify`):
  **20 scenarios (20 passed), 130 steps (130 passed)** — including all 3 Sketch9 360-degree
  torus revolve scenarios, cylindrical-body envelope preview/clear/accept, 8-body size threshold
  (`7 / 8 Bodies` at `1000 mm` and `1 / 8 Bodies` at `1 mm`), Exclude/Include mode switching
  (`8 / 8 Bodies` <-> `Select Bodies`), feature removal range fields, and cancel/reopen persistence.
- `cargo clippy --locked --workspace --all-targets --all-features -- -D warnings`: **0 warnings**.
- `cargo xtask docs` & `cargo xtask script-docs-check`: **passed**.

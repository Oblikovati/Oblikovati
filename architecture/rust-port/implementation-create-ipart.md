# Create iPart Implementation Evidence (`#3918`)

## Scope

End-to-end Rust port of **Manage > Author > Create iPart** covering all 9
scenarios in `solid-model/create-ipart/create-ipart.feature`.

## Architecture & Persistence

### Model & Persistence (`crates/model`, `crates/persistence`, `crates/session`)

- Added `crates/model/src/ipart_factory.rs` and
  `crates/model/src/ipart_factory_validate.rs` defining `IpartFactory`,
  `IpartMember`, `IpartColumn`, `IpartColumnKind` (`Parameter`, `Suppression`,
  `Property`, `Other`), and `IpartNamingOptions` with validation, row copying,
  sequential name/part-number generation, custom `Other` column creation and
  renaming (preserving existing member row cell values), and effective feature
  suppression resolution.
- Wired `DocumentSnapshot::ipart_factory` into
  `DocumentSnapshot::effective_work_geometry`,
  `DocumentSnapshot::feature_suppressed`, and
  `DocumentSnapshot::same_metadata_recipe` so activating a member with a
  suppressed feature directly drives Martensite B-rep evaluation and Model
  Browser suppression display.
- Added `crates/persistence/src/package/ipart_factory.rs` persisting the
  factory in its own schema-2 `partIpartFactory` YAML section via
  `DocumentPackage::restore_ipart_factory` and `with_ipart_factory`, wired
  through `ParameterPackageTarget`, `load/parameters.rs`, and `FileWorkspace`.

### GUI & Desktop Host (`crates/gui`, `crates/head`)

- Activated **Manage > Author > Create iPart** in
  `crates/gui/src/ribbon_panel_contents/appearance_other.rs` preserving its
  single-cell large-icon geometry for `ribbon-display/command_geometry.rs`.
- Added the dockable `iPart Author` dialog registered in `DockableRegistry`
  (`crates/gui/src/ipart_dialog/{mod,types,tabs,table,options}.rs`):
  - **Parameters**, **Properties**, **Suppression**, and **Other** category
    tabs with `>>` / `<<` transfer controls, `Click here to add value`
    (`New Item0`) creation, and inline rename preserving row cell values.
  - Member table with right-click `Insert Row` / `Delete Row`, inline
    parameter/property/other text editing, and `Compute` / `Suppress` state
    selectors.
  - Transient `iPart Options` modal (registered in
    `crates/gui/tests/dockable_window_guard/infrastructure.rs`) with
    Part Number and Member Name generation controls and live previews.
- Added the Model Browser `Table` branch (`crates/gui/src/browser_ipart.rs`)
  with right-click `Edit Table` and member row activation with active check
  markers.
- Added `crates/head/src/owner_ipart.rs` for transactional `Create iPart`,
  `Edit iPart Table`, and `Activate iPart Member` commands applying active
  member parameter expressions, document properties, and suppression state with
  scene invalidation.

## Verification

- `cargo fmt --all -- --check`
- `cargo clippy --locked --workspace --all-targets --all-features -- -D warnings`
- `cargo xtask docs && cargo xtask script-docs-check`
- `cargo test --locked -p oblikovati-model ipart_factory`
- `cargo test --locked -p oblikovati-persistence ipart_factory`
- `cargo test --locked -p oblikovati-gui --test dockable_window_guard`
- Live native Wayland BDD (`OBK_BDD_AREA=solid-model OBK_BDD_FEATURE=create-ipart`):
  9/9 scenarios passed against authentic fixtures
  `fixtures/cad/create-ipart/extrusion-d0.opd`,
  `fixtures/cad/extrusion/extrusion-rect-8mm.opd`, and
  `fixtures/cad/fillet-constant-regenerated.opd`.

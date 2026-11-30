# Edit Factory Scope Implementation Evidence (`#3918`)

## Scope

End-to-end Rust port of **Manage > Author > Edit Factory Scope** covering both
scenarios in `solid-model/edit-factory-scope/edit-factory-scope.feature`.

## Architecture & Persistence

### Model & Persistence (`crates/model`, `crates/persistence`)

- Added `IpartEditScope` (`Factory`, `Member`) with `Default` = `Factory` and
  canonical `label()` (`"Edit Factory Scope"` / `"Edit Member Scope"`) in
  `crates/model/src/ipart_factory.rs`.
- Added `#[serde(default)] pub edit_scope: IpartEditScope` and
  `IpartFactory::set_edit_scope` so newly created factories initialize to
  `Edit Factory Scope` and existing `partIpartFactory` YAML sections remain
  backward-compatible without bumping `MAX_PROGRAM_VERSION`.
- Added unit and YAML round-trip tests in
  `crates/model/src/ipart_factory_validate.rs` and
  `crates/persistence/src/package/ipart_factory.rs`.

### GUI & Desktop Host (`crates/gui`, `crates/head`)

- Added `crates/gui/assets/icons/edit-factory-scope.svg` using role sentinel
  paints (`#00ff00`, `#0000ff`, `#ff0000`, `#000`) and registered
  `IconGlyph::EditFactoryScope` in `crates/gui/src/icons/catalog.rs`.
- Extended `GuiIpartAction` (`crates/gui/src/ipart_dialog/types.rs`) with
  `GuiIpartAction::SetScope { document, scope }` gated to active Part documents
  owning an `IpartFactory`.
- Added `crates/gui/src/ribbon_panel_contents/factory_scope.rs`, wired into
  `Manage > Author` (`crates/gui/src/ribbon_panel_contents/appearance_other.rs`)
  when an iPart factory exists on the active document. Clicking the scope
  button or dropdown trigger opens a popup listing enabled `Edit Factory Scope`
  and `Edit Member Scope` choices plus a disabled/greyed-out `Edit Multiple`
  entry; selecting a scope updates the ribbon label and closes the menu.
- Wired `GuiIpartAction::SetScope` transactionally in
  `crates/head/src/owner_ipart.rs`.

## Verification

- `cargo fmt --all -- --check`
- `cargo clippy --locked --workspace --all-targets --all-features -- -D warnings`
- `cargo test --locked -p oblikovati-gui --lib icons::tests::all_shipped_command_icons_rasterize_at_go_small_and_large_sizes`
- `cargo test --locked -p oblikovati-gui --test dockable_window_guard`
- `cargo test --locked -p oblikovati-model ipart_factory`
- `cargo test --locked -p oblikovati-persistence ipart_factory`
- Live native Wayland BDD (`OBK_BDD_AREA=solid-model OBK_BDD_FEATURE=edit-factory-scope`):
  2/2 scenarios passed against `fixtures/cad/extrusion/extrusion-rect-8mm.opd`.
- `cargo xtask docs && cargo xtask script-docs-check`

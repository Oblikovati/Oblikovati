# Part Surface Sculpt Implementation Evidence

## Summary

Implemented the canonical `solid-model` Part Surface **Sculpt** feature (`sculpt`, #3918) across `model`, `martensite`, `automation`, `gui`, and `head`.

## Persisted Format

- **Reserved Part Program Version:** `73`
- **Reserved Feature Source Version:** `63`
- **Recipe Types:** `SculptOperation` (`Fill`, `Remove`, `NewSolid`), `SculptSurfaceSide` (`Direction1`, `Direction2`, `Both`), `SculptSurfaceSelection`, `SculptRecipe`, `SculptDefinition`, `ResolvedSculpt` in `crates/model/src/feature/sculpt.rs`.
- Consumed surface features are marked hidden (`set_datum_visible(..., false)`) on create/edit so they render greyed in the Model Browser.

## Kernel & Preview

- `crates/martensite/src/prism/named/blend/sculpt.rs` computes exact intersection curves via `BRepAlgoAPISection` for red live preview ribbons and evaluates B-rep partitioning via `BRepAlgoAPISplitter` / `BRepBuilderAPISewing` / `BRepBuilderAPIMakeSolid`, distinguishing completed empty removal results from invalid/non-intersecting inputs.
- Replay and persistence roundtrip tests live in `crates/martensite/tests/sketch_prism/named/rebuild/sculpt_replay.rs`.

## GUI & Desktop Host

- Command icon: `crates/gui/assets/icons/sculpt.svg` (`IconGlyph::Sculpt`).
- Ribbon placement: `3D Model > Surface > Sculpt`.
- Dockable dialog (`crates/gui/src/sculpt_dialog/`) with Fill/Remove/New Solid operation selectors, Surfaces & Solid selectors (Solid disabled for New Solid), Preview checkbox, expandable Side Selection with three per-surface side choices, OK/Cancel lifecycle, and Model Browser double-click Edit Feature hydration.
- `crates/head/src/owner_sculpt.rs` and `owner_sculpt_pick.rs` provide viewport/browser picking, red intersection curve preview ribbons, solid highlight toggling, pre-sculpt suppression evaluation during Edit Feature, and transactional commit/rollback.

## Verification

- `cargo test --locked -p oblikovati-model --lib sculpt`
- `cargo test --locked -p oblikovati-martensite --test sketch_prism sculpt_remove_sphere`
- `cargo test --locked -p oblikovati-gui --lib icons::tests::all_shipped_command_icons_rasterize_at_go_small_and_large_sizes`
- `cargo test --locked -p oblikovati-gui --test dockable_window_guard`
- Live Wayland BDD suite: `OBK_BDD_AREA=solid-model OBK_BDD_FEATURE=sculpt` (`sculpt-01` through `sculpt-05`, 5/5 scenarios).

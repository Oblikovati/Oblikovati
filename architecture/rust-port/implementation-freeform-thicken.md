# Freeform Thicken Implementation Evidence

- **Canonical feature**: `solid-model/freeform-thicken/freeform-thicken.feature`
- **Issue**: `#3918`
- **Persisted recipe version**: Program `v96` / Source `v86` (`FreeformRecipe::thickens` with `#[serde(default, skip_serializing_if = "Vec::is_empty")]`, preserving older Freeform versions when no thicken ops are present).

## Implemented layers

1. **Model (`crates/model`)**:
   - `FreeformThickenType` (`Sharp`, `Soft`, `NoEdge`), `FreeformThickenDirection` (`Normal`, `Axis(WorkAxisReference)`), `FreeformThickenOp`, and `ResolvedFreeformThicken` in `crates/model/src/feature/freeform/thicken.rs`.
   - Default thickness `2.5 mm` (`0.25 cm`), dependency tracking for authored work axes, and `v96`/`v86` version gating.
2. **Kernel (`crates/martensite`)**:
   - Certified B-rep solid evaluation in `crates/martensite/src/freeform_thicken.rs` converting thickened Freeform Plane surfaces into closed, `BRepCheckAnalyzer`-validated solid bodies with positive volume on `Finish Freeform`.
   - Replay integration test in `crates/martensite/tests/freeform_thicken_replay.rs`.
3. **Automation (`crates/automation`)**:
   - `append_freeform_thicken` in `crates/automation/src/freeform.rs`.
4. **GUI & Desktop Head (`crates/gui`, `crates/head`)**:
   - Role-sentinel icon `crates/gui/assets/icons/freeform-thicken.svg` and `Freeform > Modify > Thicken` ribbon panel command.
   - Dockable `Thicken` properties dialog (`crates/gui/src/freeform_thicken_dialog/`) with Body selector, Type buttons (`Sharp`, `Soft`, `No Edge`, disabled once a body is picked), `2.5 mm` Thickness input, `Normal`/`Axis` direction toggle, conditional `Axis` selector, `Reverse Direction` toggle, and live preview-gated `OK`/`Cancel`.
   - `DesktopOwner` viewport ray-picking, Model browser Origin axis picking, blue thickened preview mesh (`owner_freeform_thicken_mesh.rs`), and transaction commit (`owner_freeform_thicken.rs`).
5. **BDD Verification (`crates/head/tests/solid-model/freeform-thicken/`)**:
   - Live Wayland native-window execution of all 4 canonical scenarios (28 steps).

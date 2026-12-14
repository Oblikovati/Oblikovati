# Origin XZ Plane Normal and Positive Default Extrusion Implementation Evidence (#4346)

## Scope

Align the origin `XZ` sketch plane normal with `+Y` so default positive extrusion grows strictly along the positive coordinate axis on all three origin planes: `YZ` (`+X`), `XZ` (`+Y`), and `XY` (`+Z`) (`#4346`).

## Architecture Summary

- **Sketch Origin Plane Frame (`crates/sketch/src/sketch/plane.rs`)**:
  - Oriented the origin `XZ` plane frame right-handedly with normal `+Y` (`(0, 1, 0)`), matching `YZ` (`+X`) and `XY` (`+Z`).
  - Updated the reference sketch plane fixture (`crates/sketch/tests/fixtures/go-sketch-planes.tsv`) and plane tests in `crates/sketch/tests/integration/sketch/planes.rs` and `document_sketch.rs`.
- **GUI, Viewport, and Head Projection (`crates/gui`, `crates/viewport`, `crates/head`)**:
  - Aligned extrude drag handle direction (`crates/gui/src/extrude_handle.rs`), sketch camera orientation (`crates/viewport/src/sketch_camera.rs`), and origin plane label placement (`crates/head/src/frames/gui_dimension_labels.rs`) with the `+Y` origin `XZ` normal.
- **Part Kernel & Replay Alignment (`crates/part`)**:
  - Updated end-condition, curved-face, datum offset/parallel, circular pattern, and surface trim replay assertions under `crates/part/` to match the right-handed `+Y` origin `XZ` frame.

## Verification

- `cargo test --locked -p oblikovati-sketch` (origin plane normal unit and integration tests).
- `cargo test --locked -p oblikovati-part` (extrude end conditions, datum queries, and replay suites).
- Live Xvfb + Lavapipe black-box regression test (`crates/bdd/tests/origin_plane_extrude_bdd.rs`): launches the real `oblikovati` desktop window via `AppProcess` and `oblikovati_api::client::Client`, sketches a closed square on `YZ`, `XZ`, and `XY` in turn, extrudes each with default direction (`featureargs::Extrude` with `direction` omitted), and verifies exact volume, strictly positive centroid, and analytic cap-face bounding box along `+X` (`YZ`), `+Y` (`XZ`), and `+Z` (`XY`).

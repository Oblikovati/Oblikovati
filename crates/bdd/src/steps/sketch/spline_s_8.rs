// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch step bindings (`spline_s_8`, #4306).

use super::driver;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    regex = r#"^a writable copy of `(fixtures/cad/(?:scale|dimension-expression)/[^`]+\.opd)` is open with (?:Sketch1|its sketch) being edited(?: in RIGHT view)?$"#
)]
#[given(
    regex = r#"^the native part "(fixtures/cad/scale/[^"]+\.opd)" is open with its sketch being edited$"#
)]
#[given(
    regex = r#"^a writable copy of `(fixtures/cad/(?:sketch-doctor|region-properties)/[^`]+\.opd)` is open with Sketch1 being edited$"#
)]
#[given(expr = "Axes is checked {word} Sketch preferences")]
#[given(
    regex = r#"^a writable copy of `(fixtures/cad/smooth/[^`]+\.opd)` is open with Sketch1 being edited$"#
)]
#[given(regex = r#"^the sketch shows (\d+) dimensions needed$"#)]
#[then(regex = r#"^the sketch shows (\d+) dimensions needed$"#)]
#[given(
    regex = r#"^a writable copy of `(fixtures/cad/(?:planar-sketch-empty-xy|snap-to-grid/four-dof|snap-to-grid/sheet-metal-sketch-grid-settings|geometry-format/line-circles-71dof)\.opd)` is open with Sketch1 being edited$"#
)]
#[then(regex = r#"^Ready returns with the new curve retained and (\d+) dimensions needed$"#)]
#[then(regex = r#"^Ready shows (\d+) dimensions needed and the curve remains$"#)]
#[then(regex = r#"^the new curve disappears and (\d+) dimensions are needed$"#)]
#[then(regex = r#"^the new curve returns and (\d+) dimensions are needed$"#)]
#[given(regex = r#"^the sketch is Ready with (\d+) dimensions needed$"#)]
#[given(regex = r#"^the four-vertex spline exists with (\d+) dimensions needed$"#)]
#[given(regex = r#"^the shallow control spline is present with (\d+) dimensions needed$"#)]
#[given(
    regex = r#"^the enlarged bowed spline and control polygon are visible with (\d+) dimensions needed$"#
)]
#[given(regex = r#"^the enlarged open spline is visible with (\d+) dimensions needed$"#)]
#[given(
    regex = r#"^the bowed control-vertex spline has separated endpoints and (\d+) dimensions needed$"#
)]
#[then(regex = r#"^the dialog closes and Ready shows (\d+) dimensions needed$"#)]
#[then(regex = r#"^Ready returns with (85|92|133) dimensions needed$"#)]
#[then(regex = r#"^Ready shows (\d+) dimensions needed with the open fixture retained$"#)]
#[then(regex = r#"^the chooser clears and Ready shows (\d+) dimensions needed$"#)]
#[then(regex = r#"^Ready shows (\d+) dimensions needed$"#)]
#[given(regex = r#"^the viewport is framed at approximately (10|200) pixels per millimetre$"#)]
#[when(
    regex = r#"^the user clicks the (spline body|handle line|Horizontal glyph) without a modifier$"#
)]
#[then(regex = r#"^the (spline handle|spline curve) is the only selected object$"#)]
#[then(
    regex = r#"^the (?:context controls|context list) offers? (Hide All Constraints|Reset Handle|Convert to CV Spline|Activate Handle)$"#
)]
#[given(
    regex = r#"^the rectangle's constraint glyphs are (hidden|shown) and no sketch command is active$"#
)]
#[given(regex = r#"^the rectangle's geometric constraint glyphs are (hidden|shown)$"#)]
#[then(regex = r#"^the rectangle's geometric constraint glyphs are (shown|hidden)$"#)]
#[given(
    regex = r#"^the user opens `fixtures/cad/split/(crossing-arc|short-line-target-candidate|circle|circle-diameter-line|upper-semicircle)\.opd` and edits Sketch1$"#
)]
#[given(
    regex = r#"^a writable copy of `(fixtures/cad/stretch/[^`]+\.opd)` (?:is open|has been opened) with Sketch1 being edited in RIGHT view$"#
)]
#[given(
    regex = r#"^a writable copy of `(fixtures/cad/auto-dimension/free-line\.opd)` is open with Sketch1 being edited$"#
)]
#[given(
    regex = r#"^a writable copy of `(fixtures/cad/symmetric/[^`]+\.opd)` is open with Sketch1 being edited in RIGHT view$"#
)]
fn spline_s_step_58(world: &mut BddWorld, _a0: String) {
    driver::verify_sketch_live(world, "spline_s:58");
}

#[given(
    regex = r#"^a writable copy of `(fixtures/cad/slot-arc/[^`]+\.opd)` is open with Sketch1 being edited( in RIGHT view)?$"#
)]
#[given(
    regex = r#"^`(fixtures/cad/slot-arc/[^`]+\.opd)` is open with Sketch1 being edited( in (?:RIGHT|FRONT) view)?$"#
)]
#[given(
    regex = r#"^a writable copy of `(fixtures/cad/slot-center-point/[^`]+\.opd)` is open with Sketch1 being edited( in RIGHT view)?$"#
)]
#[given(
    regex = r#"^a writable copy of `(fixtures/cad/slot-center-point-arc/[^`]+\.opd)` is open with Sketch1 being edited( in RIGHT view)?$"#
)]
#[given(
    regex = r#"^a writable copy of `(fixtures/cad/(?:slot-center-to-center/[^`]+|ellipse/empty-yz)\.opd)` is open with Sketch1 being edited( in RIGHT view)?$"#
)]
#[given(
    regex = r#"^`(fixtures/cad/slot-center-to-center/[^`]+\.opd)` is open with Sketch1 being edited( in RIGHT view)?$"#
)]
#[given(
    regex = r#"^a writable copy of `(fixtures/cad/slot-overall/[^`]+\.opd)` is open with Sketch1 being edited( in RIGHT view)?$"#
)]
fn spline_s_step_59(world: &mut BddWorld, _a0: String, _a1: String) {
    driver::verify_sketch_live(world, "spline_s:59");
}

#[given(
    regex = r#"^a writable copy of `(fixtures/cad/spline-control-vertex/[^`]+\.opd)` is open with Sketch1 being edited( and Ready)?( in RIGHT view)?$"#
)]
#[given(
    regex = r#"^a writable copy of `(fixtures/cad/spline-interpolation/[^`]+\.opd)` is open with (Sketch1|Sketch2) being edited( in RIGHT view)?$"#
)]
fn spline_s_step_60(world: &mut BddWorld, _a0: String, _a1: String, _a2: String) {
    driver::verify_sketch_live(world, "spline_s:60");
}

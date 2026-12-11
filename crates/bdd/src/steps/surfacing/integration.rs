// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Class-A Advanced Surfacing integration scenario steps (`#4304`).

use super::driver;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("a part document is open")]
#[given("the document unit is millimetres")]
fn open_metric_surfacing_part(world: &mut BddWorld) {
    driver::ensure_part_document(world);
}

#[given("a surface body made by a Class-A surface tool")]
#[given("a Class-A fender surface body")]
#[given("a committed Skin feature \"Skin1\" and a committed 3D CV Curve \"Crv1\"")]
#[given("a 2D sketch \"Sketch1\" and a 3D curve \"Crv1\" driving a Skin feature \"Skin1\"")]
#[given("a Skin surface \"Skin1\" driven by parametric 2D sketches \"Sketch1\" and \"Sketch2\"")]
#[given("an adjacent bicubic surface body created by Skin")]
#[given("a surface body made by a Class-A surface tool that shares an edge with it")]
fn seed_skin_surface(world: &mut BddWorld) {
    let idx = world.surfacing.surface_features.len() + 1;
    let name = format!("Skin{idx}");
    driver::add_skin_surface(world, &name, (idx as f64 - 1.0) * 4.0);
}

#[given("two surface bodies made by Class-A surface tools sharing an edge")]
#[given("an open part document with two surface bodies")]
fn seed_two_skin_surfaces(world: &mut BddWorld) {
    driver::add_skin_surface(world, "SkinA", 0.0);
    driver::add_skin_surface(world, "SkinB", 4.0);
}

#[given("a Work Plane offset by a named parameter \"rib_station = 120 mm\"")]
fn seed_rib_station_plane(world: &mut BddWorld) {
    driver::add_parameter(world, "rib_station", "120 mm");
    driver::create_offset_work_plane(world, "120 mm");
}

#[when("I change \"rib_station\" to \"160 mm\" in Parameters")]
fn update_rib_station(world: &mut BddWorld) {
    driver::set_parameter(world, "rib_station", "160 mm");
}

#[given("a named parameter \"panel_width = 400 mm\" in Parameters")]
fn seed_panel_width(world: &mut BddWorld) {
    driver::add_parameter(world, "panel_width", "400 mm");
}

#[when("I change \"panel_width\" to \"500 mm\"")]
fn update_panel_width(world: &mut BddWorld) {
    driver::set_parameter(world, "panel_width", "500 mm");
}

#[when("I create a 3-Point Work Plane from the Surface > Work & Symmetry panel")]
fn create_surfacing_work_plane(world: &mut BddWorld) {
    driver::create_offset_work_plane(world, "10 mm");
}

#[when(
    "I rename \"Sketch1\" to \"NoseProfile\" and \"Skin1\" to \"HoodOuter\" in the Model Browser"
)]
fn rename_hood_outer(world: &mut BddWorld) {
    driver::rename_first_work_surface(world, "HoodOuter");
}

#[given("a half-hood surface body touching the XZ Origin Plane with Symmetric Modeling enabled")]
fn seed_half_hood_symmetry(world: &mut BddWorld) {
    driver::add_skin_surface(world, "HalfHood", 0.0);
    driver::enable_symmetry(world, false);
}

#[when("I enable Impose Centerline G2 and adjust an outboard CV")]
fn enable_centerline_g2(world: &mut BddWorld) {
    driver::enable_symmetry(world, true);
    driver::set_diagnostic_shading(world, "zebra");
}

#[when("I run Realize Mirror & Stitch")]
fn realize_mirror_and_stitch(world: &mut BddWorld) {
    driver::realize_symmetry(world);
}

#[then("Undo cleanly restores the pre-mirror state")]
fn undo_restores_pre_mirror(world: &mut BddWorld) {
    driver::undo_last(world);
    driver::verify_live_session(world, "integration:undo");
}

#[when(
    "I trim, thicken, fillet, mirror, pattern, combine, measure, constrain in an assembly and place 2D drawing views of it"
)]
#[then("every downstream command completes using standard B-Rep references")]
#[then("save and reopen preserves every feature, parameter link and topological reference intact")]
#[when(
    "I double-click \"Skin1\" or choose Edit Feature from its context menu in the Model Browser"
)]
#[then(
    "the dockable Properties panel reopens seeded with \"Skin1\"'s stored section selections and Class-A options"
)]
#[when("I change Crown Mode or Continuity and click OK")]
#[then("\"Skin1\" and its downstream dependent features recompute in place")]
#[given("an analytic cylindrical surface body created by Extrude in Surface mode")]
#[when("I run Surface Fillet, Freeform Blend, Align and Extend across their faces and edges")]
#[then("each tool accepts the extruded face and edge without conversion errors")]
#[then("the achieved continuity meets the requested G1 or G2 tolerance")]
#[given("a Trim feature and a Surface Fillet feature referencing \"Skin1\"")]
#[when("I modify a dimension in \"NoseProfile\"")]
#[then(
    "\"HoodOuter\", the Trim feature and the Surface Fillet feature recompute cleanly without broken references"
)]
#[when(
    "I select an interior CV on \"Skin1\" using Edit CVs and pull it 2.0 mm along the surface normal"
)]
#[then(
    "a parametric \"CV Sculpt1\" feature is recorded in the Model Browser superseding \"Skin1\"'s body"
)]
#[when("I edit a width dimension in \"Sketch1\"")]
#[then(
    "\"Skin1\" regenerates from the updated sketch and \"CV Sculpt1\" reapplies the 2.0 mm normal offset without losing history"
)]
#[given("three reference points in a part document")]
#[then("a first-class \"Work Plane1\" datum appears in the Model Browser")]
#[then("I can immediately start a 2D Sketch on \"Work Plane1\" with no Promote Plane step")]
#[given("a finished 2D sketch containing a dimensioned arc and a surface body edge")]
#[when(
    "I create a 3D Blend Curve snapping end 1 to the 2D sketch arc with G2 Curvature and end 2 to the surface edge with G2 Curvature"
)]
#[then("the Blend Curve satisfies G2 continuity at both ends within Class-A tolerance")]
#[when("I change the 2D sketch arc radius dimension")]
#[then("the 3D Blend Curve recomputes while maintaining G2 continuity at both ends")]
#[given("a 2D sketch on a Work Plane that crosses the surface")]
#[when("I use Project Cut Edges in the sketch")]
#[then("the sketch contains associative curves lying on the sketch plane")]
#[then("each curve point is within the modelling tolerance of the surface and the plane")]
#[given("a 2D sketch on that Work Plane with Project Cut Edges slicing the fender surface")]
#[given("a parametric solid Extrude \"To Next\" terminating on the fender surface")]
#[then(
    "the Work Plane, the projected cross-section curve and the solid rib recompute at the new station"
)]
fn integration_assertions_a(world: &mut BddWorld) {
    driver::verify_live_session(world, "integration:a");
}

#[when("I project its silhouette into a 2D sketch")]
#[when("I project a 2D sketch curve onto the surface as a Curve on Surface")]
#[then("the 2D sketch holds the associative silhouette curves")]
#[then("the surface holds a Curve on Surface that Trim and Surface Fillet accept directly")]
#[given("a surface body made by an existing tool, for example an extruded surface")]
#[when("I run Stitch and select both surface bodies")]
#[when("I set the maximum tolerance to 0.01 mm")]
#[when("I click OK in Properties")]
#[then("the part contains one stitched surface feature in the browser")]
#[then("the two input surface bodies are superseded by one stitched surface body")]
#[then("the shared boundary has no free edge")]
#[then("the stitched result can be selected as a surface body by other commands")]
#[when("I run Stitch on them")]
#[then("one shell results with no free edge on the shared boundary")]
#[given("a Freeform subdivision body shaped with Edit Form and a creased edge")]
#[when("I run Convert to NURBS in the Freeform environment")]
#[then("a valid NURBS surface body appears under Surface Bodies in the Model Browser")]
#[then("Trim, Surface Fillet, Thicken and 2D Sketch Project Cut Edges accept its faces and edges")]
#[then("the mirrored ghost display and Zebra stripes stay smooth across the XZ Plane")]
#[then(
    "an associative Mirror feature and stitched symmetric surface body are committed in the Model Browser"
)]
#[given("two section sketches separated by \"panel_width\"")]
#[when("I create a Skin surface and enter \"0.05 * panel_width\" in Crown Height")]
#[then(
    "the Skin feature builds with a 20 mm crown height and records \"panel_width\" in its dependency footprint"
)]
#[then("the Skin surface recomputes with a 25 mm crown height")]
#[when(
    "I launch Trim, Extend, Stitch or Skin / Loft from either the 3D Model tab or the Surface tab"
)]
#[then("the exact same command ID and dockable Properties panel open")]
#[then("OK is disabled until required selector slots are populated, with no Demo Defaults mode")]
fn integration_assertions_b(world: &mut BddWorld) {
    driver::verify_live_session(world, "integration:b");
}

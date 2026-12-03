// SPDX-License-Identifier: GPL-2.0-only
//! Joining separate oblique segments through the native Coincident tool.
use super::*;
use cucumber::{given, then, when};
use oblikovati_model::sketch::Sketch2D;
use oblikovati_viewport::ViewportPhysicalKey;

#[given("two separate oblique segments in the recorded endpoint-join fixture")]
fn separate_segments(world: &mut ApplicationWorld) {
    super::coincident_context::draw_oblique_lines(world);
    world.record_initial_sketch();
}
#[when("I invoke Coincident")]
#[when("the user invoke Coincident")]
pub(super) fn invoke_coincident(world: &mut ApplicationWorld) {
    if !world.frame.runs.iter().any(|run| run.text == "Coincident") {
        world.click(super::super::ribbon_display::compact_panel_point(
            world,
            "Constrain",
        ));
        world.pump(Vec::new());
    }
    let pos = diagnostics::pointer_pixels(world.run("Coincident").center());
    world.click(pos);
}
#[when("I select the first segment end followed by the second segment start")]
#[when("the user select the first segment end followed by the second segment start")]
fn join_endpoints(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    let ends = endpoints(&geometry);
    let first = world.sketch_pixel_of(ends[0]);
    let second = world.sketch_pixel_of(ends[1]);
    world.sketch_click(first);
    world.sketch_click(second);
}
fn endpoints(geometry: &Sketch2D) -> [[f64; 2]; 2] {
    let ids = [
        geometry.lines()[0].endpoints[1],
        geometry.lines()[1].endpoints[0],
    ];
    ids.map(|id| geometry.point(id).unwrap().position)
}
#[then("the endpoints meet at a new shared visible location")]
#[then("the selected endpoints share a visible location and a Coincident marker appears")]
fn endpoints_meet(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    assert_eq!(geometry.geometric_constraints().count(), 1);
    let pixels = endpoints(&geometry).map(|point| world.sketch_pixel_of(point));
    assert!((pixels[0][0] - pixels[1][0]).abs() <= 1 && (pixels[0][1] - pixels[1][1]).abs() <= 1);
}
#[then("both segments change their visible extent or placement")]
fn both_segments_change(world: &mut ApplicationWorld) {
    let after = endpoints(&world.edited_geometry());
    let before = endpoints(&world.observed_sketch.as_ref().unwrap().geometry);
    assert_ne!(before[0], after[0]);
    assert_ne!(before[1], after[1]);
}
#[then("the prompt returns to first curve or point")]
#[then("the command requests its first curve or point again")]
fn ready_for_next_pick(world: &mut ApplicationWorld) {
    world.expect_status("Coincident: Select first curve or point");
    assert!(!world.state().sketch_at_ready);
}
#[then("the joined geometry remains")]
fn joined_remains(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_at_ready);
    endpoints_meet(world);
}
#[when("I press F8")]
#[when("the user press F8")]
fn show_constraint_marks(world: &mut ApplicationWorld) {
    world.key(ViewportPhysicalKey::F8, false);
}
#[then("constraint markers are displayed including the marker at the joint")]
fn joint_marker(world: &mut ApplicationWorld) {
    world.expect_annotation("C");
    let mark = world
        .app()
        .owner
        .sketch_constraint_marks()
        .into_iter()
        .find(|mark| mark.text == "C")
        .expect("expected a Coincident mark");
    let geometry = world.edited_geometry();
    assert_eq!(mark.at, endpoints(&geometry)[0]);
}

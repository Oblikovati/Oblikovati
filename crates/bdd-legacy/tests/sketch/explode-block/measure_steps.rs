// SPDX-License-Identifier: GPL-2.0-only
//! Scenario 06 `explode-block` BDD steps: measured line, insertion-point cross, and history.
use super::super::super::ApplicationWorld;
use super::helpers::*;
use cucumber::{given, then, when};
use oblikovati_viewport::ViewportPhysicalKey;

// Pick off-center along the 20.6514 cm line so Measure selects the Curve rather than Middle Point.
const MEASURED_LINE_PICK: [f64; 2] = [5.0, 5.0];
const INSERTION_POINT: [f64; 2] = [0.0, 5.0];

#[given("the isolated Block1:1 Curve measures 206.514 mm before explosion")]
fn isolated_block1_1_measures_206_514(world: &mut ApplicationWorld) {
    fit_view(world);
    world.expect_text("Block1:1");
    let inst = block_instance(world, "Block1:1");
    assert_eq!(inst.definition(), "Block1");
    world.key(ViewportPhysicalKey::M, false);
    let target = world.sketch_pixel_of(MEASURED_LINE_PICK);
    world.hover(target);
    world.sketch_click(target);
    world.expect_measure("Selection 1: Curve");
    world.expect_measure("Length 206.514 mm");
    world.escape();
    settle(world);
}

#[given("its definition color is Cyan while its instance color is Default")]
fn def_cyan_instance_default(world: &mut ApplicationWorld) {
    let def = block_definition(world, "Block1");
    let color = def.color().expect("Block1 Cyan definition color");
    assert_eq!([color.r, color.g, color.b], [0, 255, 255]);
    let inst = block_instance(world, "Block1:1");
    assert!(inst.color().is_none(), "expected Default instance color");
}

#[when("the user choose Explode on that instance")]
fn choose_explode_on_instance(world: &mut ApplicationWorld) {
    explode_browser_instance(world, "Block1:1");
}

#[then("Block1:1 disappears and definition Block1 remains")]
fn block1_1_disappears_def_remains(world: &mut ApplicationWorld) {
    world.expect_no_text("Block1:1");
    world.expect_text("Block1");
    assert!(
        world
            .state()
            .browser
            .as_ref()
            .expect("browser")
            .block_instances
            .is_empty()
    );
    assert_eq!(world.state().sketch_block_names, ["Block1"]);
    assert_eq!(world.edited_geometry().lines().len(), 1);
}

#[when("the user measure the exploded Curve")]
fn measure_exploded_curve(world: &mut ApplicationWorld) {
    world.key(ViewportPhysicalKey::M, false);
    let target = world.sketch_pixel_of(MEASURED_LINE_PICK);
    world.hover(target);
    world.sketch_click(target);
    settle(world);
}

#[then("its displayed length is 206.514 mm")]
fn displayed_length_206_514(world: &mut ApplicationWorld) {
    world.expect_measure("Selection 1: Curve");
    world.expect_measure("Length 206.514 mm");
}

#[then("Block1:1 and its insertion-point cross return")]
fn block1_1_and_insertion_cross_return(world: &mut ApplicationWorld) {
    clear_canvas_selection(world);
    world.expect_text("Block1:1");
    let inst = block_instance(world, "Block1:1");
    assert!((inst.position()[0] - INSERTION_POINT[0]).abs() < 1e-4);
    assert!((inst.position()[1] - INSERTION_POINT[1]).abs() < 1e-4);
    assert!(world.edited_geometry().lines().is_empty());
    let cross_px = world.sketch_pixel_of(INSERTION_POINT);
    let capture = capture_viewport(world);
    // The line extends right (+X) and the green Y-axis lies on dx == 0, so the
    // left arm of the Plus marker (dx < 0) uniquely identifies the insertion-point cross.
    let left_arm = (-6..=-2).any(|dx| {
        (-1..=1).any(|dy| {
            pixel_matches(
                &capture,
                [cross_px[0] + dx, cross_px[1] + dy],
                ColorKind::Cyan,
            )
        })
    });
    assert!(
        left_arm,
        "expected Cyan insertion-point cross left arm near {cross_px:?}"
    );
}

#[then("the instance disappears again and the line remains")]
fn instance_disappears_again_line_remains(world: &mut ApplicationWorld) {
    world.expect_no_text("Block1:1");
    assert!(
        world
            .state()
            .browser
            .as_ref()
            .expect("browser")
            .block_instances
            .is_empty()
    );
    let geometry = world.edited_geometry();
    assert_eq!(geometry.lines().len(), 1);
    let [a, b] = geometry.lines()[0]
        .endpoints
        .map(|id| geometry.point(id).expect("pt").position);
    let length_mm = (b[0] - a[0]).hypot(b[1] - a[1]) * 10.0;
    assert!(
        (length_mm - 206.514).abs() < 0.01,
        "expected 206.514 mm exploded line, got {length_mm:.3} mm"
    );
}

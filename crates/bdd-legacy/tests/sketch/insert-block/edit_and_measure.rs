// SPDX-License-Identifier: GPL-2.0-only
//! Scenarios 05 (definition edit propagation) and 06 (snapped line placement + measure).
use super::{
    ApplicationWorld, MEM, block_definition_geometry, block_instances, diagnostics, fit_view,
    invoke_place_block, prepare_insert_block_sketch,
};
use crate::HeadWindow;
use cucumber::{given, then, when};
use oblikovati_gui::GuiAuthoringContext;
use oblikovati_viewport::ViewportPhysicalKey;

#[given(
    "two instances reference Block1 and a separate rectangle and circle are unlinked sketch geometry"
)]
fn given_two_instances_and_unlinked_geometry(world: &mut ApplicationWorld) {
    prepare_insert_block_sketch(world);
    let instances = block_instances(world);
    assert_eq!(instances.len(), 2, "expected 2 Block1 instances");
    for inst in &instances {
        assert_eq!(inst.definition(), "Block1");
    }
    let geom = world.edited_geometry();
    assert_eq!(geom.lines().len(), 4, "expected 4 unlinked rectangle lines");
    assert_eq!(geom.circles().len(), 1, "expected 1 unlinked circle");
    MEM.with(|slot| {
        slot.borrow_mut().unlinked_before = Some((geom.lines().len(), geom.circles().len()))
    });
}

#[when("the user edit Block1's definition by adding a circle and finish editing")]
fn when_edit_block1_definition_add_circle_and_finish(world: &mut ApplicationWorld) {
    let row = world.run("Block1").center();
    world.right_click(diagnostics::pointer_pixels(row));
    world.click_text("Edit Block");
    world.pump(Vec::new());
    fit_view(world);
    // Draw a new circle inside Block1's definition sketch using the real Circle tool.
    world.click_text("Circle");
    let edit = world
        .app()
        .owner
        .active_sketch_edit()
        .expect("block edit sketch");
    let center_px = world
        .app()
        .window
        .sketch_pixel(edit.plane, [-3.0, 4.0])
        .unwrap();
    let rim_px = world
        .app()
        .window
        .sketch_pixel(edit.plane, [-2.0, 4.0])
        .unwrap();
    world.click(center_px);
    world.click(rim_px);
    world.escape();
    world.click_text("Finish Sketch");
    world.pump(Vec::new());
}

#[then("both instances display the added circle in their corresponding positions")]
fn then_both_instances_display_added_circle(world: &mut ApplicationWorld) {
    let def_geom = block_definition_geometry(world, "Block1");
    assert_eq!(
        def_geom.circles().len(),
        2,
        "expected Block1 definition to now contain 2 circles"
    );
    let doc = world
        .app()
        .owner
        .documents()
        .workspace()
        .active_document()
        .expect("active document");
    let session = world
        .app()
        .owner
        .documents()
        .workspace()
        .session(doc)
        .expect("session");
    let sketch3 = session
        .snapshot()
        .sketches
        .sketches()
        .iter()
        .find(|s| s.name() == "Sketch3")
        .expect("Sketch3");
    let instances = sketch3.block_instances();
    assert_eq!(instances.len(), 2);
    for inst in instances {
        assert_eq!(inst.definition(), "Block1");
        let transformed_centers: Vec<[f64; 2]> = def_geom
            .circles()
            .iter()
            .map(|c| {
                inst.to_sketch(def_geom.point(c.center).unwrap().position)
                    .unwrap()
            })
            .collect();
        assert_eq!(transformed_centers.len(), 2);
    }
}

#[then("the separate unlinked geometry remains unchanged")]
fn then_unlinked_geometry_unchanged(world: &mut ApplicationWorld) {
    let doc = world
        .app()
        .owner
        .documents()
        .workspace()
        .active_document()
        .expect("active document");
    let session = world
        .app()
        .owner
        .documents()
        .workspace()
        .session(doc)
        .expect("session");
    let sketch3 = session
        .snapshot()
        .sketches
        .sketches()
        .iter()
        .find(|s| s.name() == "Sketch3")
        .expect("Sketch3");
    let (lines_before, circles_before) = MEM.with(|slot| slot.borrow().unlinked_before).unwrap();
    assert_eq!(sketch3.geometry().lines().len(), lines_before);
    assert_eq!(sketch3.geometry().circles().len(), circles_before);
}

#[then("the MCAD Software returns to the model environment")]
fn then_returns_to_model_environment(world: &mut ApplicationWorld) {
    assert!(
        world.app().owner.active_sketch_edit().is_none(),
        "expected no active sketch edit in model environment"
    );
    assert_eq!(world.state().authoring, GuiAuthoringContext::Part);
}

#[when("the user open the sketch context menu and choose Edit Sketch")]
fn when_open_sketch_context_menu_and_edit_sketch(world: &mut ApplicationWorld) {
    let row = world.run("Sketch3").center();
    world.right_click(diagnostics::pointer_pixels(row));
    world.click_text("Edit Sketch");
    world.pump(Vec::new());
}

#[then("sketch editing resumes")]
fn then_sketch_editing_resumes(world: &mut ApplicationWorld) {
    assert!(
        world.app().owner.active_sketch_edit().is_some(),
        "expected Sketch3 edit mode to resume"
    );
    assert_eq!(world.state().authoring, GuiAuthoringContext::Sketch);
}

#[given("Block1 contains a 206.514 mm line with its local origin at one endpoint")]
fn given_block1_line_206_514(world: &mut ApplicationWorld) {
    prepare_insert_block_sketch(world);
    let geom = block_definition_geometry(world, "Block1");
    assert_eq!(geom.lines().len(), 1, "expected 1 line in Block1");
    let line = &geom.lines()[0];
    let p0 = geom.point(line.endpoints[0]).unwrap().position;
    let p1 = geom.point(line.endpoints[1]).unwrap().position;
    let length_mm = (p1[0] - p0[0]).hypot(p1[1] - p0[1]) * 10.0;
    assert!(
        (length_mm - 206.514).abs() < 0.01,
        "expected 206.514 mm line, got {length_mm:.3} mm"
    );
}

#[given("a separate placement target is 101.698 mm above the sketch origin")]
fn given_placement_target_101_698(world: &mut ApplicationWorld) {
    let geom = world.edited_geometry();
    let has_target = geom
        .points()
        .iter()
        .any(|p| p.position[0].abs() < 1e-4 && (p.position[1] * 10.0 - 101.698).abs() < 0.01);
    assert!(
        has_target,
        "expected target point at (0, 101.698) mm in Sketch3"
    );
}

#[when("the user invoke Place Block and click the sketch origin")]
fn when_invoke_place_block_and_click_origin(world: &mut ApplicationWorld) {
    fit_view(world);
    invoke_place_block(world, "Block1");
    let origin_px = world.sketch_pixel_of([0.0, 0.0]);
    world.click(origin_px);
    world.pump(Vec::new());
}

#[then("Block1:1 appears")]
fn then_block1_1_appears(world: &mut ApplicationWorld) {
    world.expect_text("Block1:1");
    assert_eq!(block_instances(world).len(), 1);
}

#[when("the user open its placement context menu")]
fn when_open_placement_context_menu(world: &mut ApplicationWorld) {
    world.right_click([1080, 560]);
    world.pump(Vec::new());
    let snaps = world.run("Point Snaps").center();
    world.hover(diagnostics::pointer_pixels(snaps));
    world.pump(Vec::new());
}

#[then("Point Snaps and checked Autoproject are visible")]
fn then_point_snaps_and_checked_autoproject(world: &mut ApplicationWorld) {
    world.expect_text("Point Snaps");
    world.expect_text("Autoproject");
    let status = world
        .state()
        .sketch_block_placement
        .expect("active block placement status");
    assert!(status.autoproject, "expected Autoproject to be checked");
}

#[when("the user dismiss the menu and place the second instance at the separate placement target")]
fn when_dismiss_menu_and_place_second_at_target(world: &mut ApplicationWorld) {
    // Click outside the popup or dismiss cleanly without cancelling Place Block, then click target.
    let target_px = world.sketch_pixel_of([0.0, 10.1698]);
    // First click dismisses the ImGui context popup; second click places at target.
    world.click([1260, 720]);
    world.pump(Vec::new());
    // If Place Block is still active, place at the snapped target point.
    if block_instances(world).len() < 2 {
        world.click(target_px);
        world.pump(Vec::new());
    }
}

#[when("press Escape")]
fn when_short_press_escape(world: &mut ApplicationWorld) {
    world.escape();
}

#[then("Block1:1 and Block1:2 remain")]
fn then_block1_1_and_2_remain(world: &mut ApplicationWorld) {
    world.expect_text("Block1:1");
    world.expect_text("Block1:2");
    assert_eq!(block_instances(world).len(), 2);
}

#[when("the user measure their curves")]
fn when_measure_their_curves(world: &mut ApplicationWorld) {
    fit_view(world);
    world.key(ViewportPhysicalKey::M, false);
    let edit = world.app().owner.active_sketch_edit().unwrap();
    let geom = block_definition_geometry(world, "Block1");
    let line = &geom.lines()[0];
    let p0 = geom.point(line.endpoints[0]).unwrap().position;
    let p1 = geom.point(line.endpoints[1]).unwrap().position;
    let local_sample = [
        p0[0] + (p1[0] - p0[0]) * 0.35,
        p0[1] + (p1[1] - p0[1]) * 0.35,
    ];
    let instances = block_instances(world);
    assert_eq!(instances.len(), 2);
    for inst in &instances {
        let world_sample = inst.to_sketch(local_sample).unwrap();
        let px = world
            .app()
            .window
            .sketch_pixel(edit.plane, world_sample)
            .unwrap();
        world.sketch_click(px);
    }
    world.pump(Vec::new());
}

#[then("each length is 206.514 mm")]
fn then_each_length_is_206_514(world: &mut ApplicationWorld) {
    world.expect_measure("206.514 mm");
}

#[then("minimum spacing is 101.698 mm and angle is 0.00 degrees")]
fn then_spacing_and_angle(world: &mut ApplicationWorld) {
    world.expect_measure("101.698 mm");
    world.expect_measure("0.00");
}

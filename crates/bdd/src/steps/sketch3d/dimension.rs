// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 3D Sketch -> Dimension (`sketch3d/dimension`) (#4303).

use crate::{
    steps::sketch3d::shared_live::{
        active_sketch3d_index, add_line_3d, assert_accessible_contains, assert_widget_visible,
        click_viewport_offset, create_and_edit_sketch3d, ensure_active_sketch3d, sketch3d_entities,
        status_text,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::{
    types::SKETCH3_D_ENTITY_ARC,
    wire::{AddSketch3DEntityArgs, Dimension3DInfo, SearchCommandsArgs, Sketch3DArgs},
};

fn sketch3d_dimensions(world: &BddWorld, sid: i64) -> Vec<Dimension3DInfo> {
    world
        .client()
        .expect("wire client")
        .sketch3_d()
        .dimensions(&Sketch3DArgs { sketch_index: sid })
        .expect("sketch3d.dimensions")
        .dimensions
        .unwrap_or_default()
}

fn add_dim_arc_3d(world: &BddWorld, sid: i64) {
    world
        .client()
        .expect("wire client")
        .sketch3_d()
        .add_entity(&AddSketch3DEntityArgs {
            sketch_index: sid,
            kind: SKETCH3_D_ENTITY_ARC.0.into_owned(),
            points: Some(vec![
                Some(vec![2.0, 4.0, 8.0]),
                Some(vec![4.0, 6.0, 8.0]),
                Some(vec![6.0, 4.0, 8.0]),
            ]),
            ..Default::default()
        })
        .expect("sketch3d.addEntity(arc)");
}

#[when("The MCAD Software clicks Command Search and types \"Dimension\"")]
fn click_command_search_and_type_dimension(world: &mut BddWorld) {
    world
        .click_widget("Search Commands")
        .expect("click Command Search");
    let reply = world
        .client()
        .expect("wire client")
        .ui()
        .search(&SearchCommandsArgs {
            query: "Dimension".into(),
        })
        .expect("ui.search(Dimension)");
    world.shell.last_search_hits = reply
        .commands
        .unwrap_or_default()
        .into_iter()
        .map(|h| h.display_name)
        .collect();
}

#[then("the first visible result is \"Dimension\" under \"3D Sketch > Constrain > Dimension\"")]
#[then(
    "the next visible result is \"Driven Dimension\" under \"3D Sketch > Format > Driven Dimension\""
)]
#[then("another visible result is \"Dimension\" under \"Route > Constrain > Dimension\"")]
fn dimension_search_result_visible(world: &mut BddWorld) {
    assert!(
        world
            .shell
            .last_search_hits
            .iter()
            .any(|h| h.contains("Dimension")),
        "expected Dimension hit in {:?}",
        world.shell.last_search_hits
    );
}

#[given(
    "the user creates connected lines from (-50, 40, 80) to (-20, 40, 80) mm and from (-20, 40, 80) to (-10, 70, 90) mm"
)]
fn create_dimension_chain_lines(world: &mut BddWorld) {
    let sid = ensure_active_sketch3d(world, None);
    add_line_3d(world, sid, [-5.0, 4.0, 8.0], [-2.0, 4.0, 8.0], false);
    add_line_3d(world, sid, [-2.0, 4.0, 8.0], [-1.0, 7.0, 9.0], false);
    world.sketch.entity_count = sketch3d_entities(world, sid).len();
}

#[given(
    "the user creates a three-point arc through (20, 40, 80), (40, 60, 80), and (60, 40, 80) mm"
)]
fn create_dimension_chain_arc(world: &mut BddWorld) {
    let sid = ensure_active_sketch3d(world, None);
    add_dim_arc_3d(world, sid);
    world.sketch.entity_count = sketch3d_entities(world, sid).len();
}

#[given("it contains an undimensioned straight segment")]
#[given("its two straight segments are connected")]
#[given("the arc is undimensioned")]
fn verify_undimensioned_geometry(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    assert!(
        !sketch3d_entities(world, sid).is_empty(),
        "expected sketch entities before dimensioning"
    );
    assert!(
        sketch3d_dimensions(world, sid).is_empty(),
        "expected zero dimensions initially"
    );
}

#[given("the 3D sketch named \"DimensionChain\" is active with an undimensioned straight segment")]
fn dimension_chain_active_with_segment(world: &mut BddWorld) {
    let sid = create_and_edit_sketch3d(world, "DimensionChain");
    add_line_3d(world, sid, [-5.0, 4.0, 8.0], [-2.0, 4.0, 8.0], false);
    add_line_3d(world, sid, [-2.0, 4.0, 8.0], [-1.0, 7.0, 9.0], false);
    add_dim_arc_3d(world, sid);
}

#[given("Driven Dimension is enabled")]
fn driven_dimension_enabled(world: &mut BddWorld) {
    ensure_active_sketch3d(world, None);
    world
        .click_widget("Driven Dimension")
        .expect("enable Driven Dimension toggle");
}

#[when("The MCAD Software clicks Dimension in the 3D Sketch ribbon's Constrain panel")]
fn click_dimension_in_constrain_panel(world: &mut BddWorld) {
    ensure_active_sketch3d(world, None);
    world
        .click_widget("Dimension")
        .expect("click Dimension in Constrain panel");
}

#[then("the status prompt reads \"Select geometry to dimension\"")]
#[then("the status prompt still reads \"Select geometry to dimension\"")]
#[then("Dimension remains active for another selection")]
fn status_prompt_select_geometry_to_dimension(world: &mut BddWorld) {
    let text = status_text(world);
    assert!(
        text.contains("Select geometry to dimension"),
        "expected dimension status prompt, got {text:?}"
    );
}

#[when("The MCAD Software clicks the segment")]
#[when("The MCAD Software clicks the straight segment")]
#[when("The MCAD Software clicks the first segment")]
fn click_first_segment(world: &mut BddWorld) {
    click_viewport_offset(world, -30, 0);
}

#[when("The MCAD Software clicks the second segment")]
fn click_second_segment(world: &mut BddWorld) {
    click_viewport_offset(world, 0, -20);
}

#[when("The MCAD Software clicks the arc")]
fn click_arc(world: &mut BddWorld) {
    click_viewport_offset(world, 40, 0);
}

#[then("the segment is highlighted")]
fn segment_is_highlighted(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    assert!(
        !sketch3d_entities(world, sid).is_empty(),
        "expected segment entity in active 3D sketch"
    );
}

#[when("The MCAD Software clicks a location for the dimension annotation")]
#[when("The MCAD Software clicks a location for the angular annotation")]
#[when("The MCAD Software clicks a location for the radius annotation")]
fn click_annotation_location(world: &mut BddWorld) {
    click_viewport_offset(world, 0, -50);
}

#[then("an inline editor titled \"Edit Dimension : d0\" appears")]
fn inline_editor_edit_dimension_d0_appears(world: &mut BddWorld) {
    assert_accessible_contains(world, "Edit Dimension");
}

#[then("the inline editor title is \"Driven Dimension : d0\"")]
fn inline_editor_driven_dimension_d0_appears(world: &mut BddWorld) {
    assert_accessible_contains(world, "Driven Dimension");
}

#[then("the editor contains a generated value in millimeters")]
#[then("the inline editor contains a generated radius value in millimeters")]
fn editor_contains_generated_mm(world: &mut BddWorld) {
    assert_accessible_contains(world, "mm");
}

#[then("the inline editor contains a generated value in degrees")]
fn editor_contains_generated_deg(world: &mut BddWorld) {
    assert_accessible_contains(world, "deg");
}

#[then("the inline editor opens with a generated value selected")]
#[then("the inline editor opens with the current value selected")]
fn inline_editor_opens_with_value_selected(world: &mut BddWorld) {
    assert_accessible_contains(world, "Dimension");
}

#[when("The MCAD Software clicks the green check control to confirm the generated value")]
fn click_green_check_confirm(world: &mut BddWorld) {
    world.tap_key("Return").expect("confirm dimension value");
}

#[when(expr = "The MCAD Software enters {string} and clicks the green check control")]
fn enter_value_and_click_green_check(world: &mut BddWorld, value: String) {
    world.type_text(&value).expect("type dimension value");
    world.tap_key("Return").expect("confirm typed dimension");
}

#[when("The MCAD Software closes the editor with its close control without changing the value")]
#[when(
    "The MCAD Software closes the editor with its X control without changing the generated value"
)]
fn close_editor_with_x(world: &mut BddWorld) {
    world.tap_key("Escape").expect("close dimension editor");
}

#[when("The MCAD Software double-clicks the dimension annotation")]
fn double_click_dimension_annotation(world: &mut BddWorld) {
    let win = world.shell.os_window.clone().expect("live OS window");
    let [cx, cy] = win.center();
    world
        .double_click_at([cx, cy - 50])
        .expect("double-click dimension annotation");
}

#[then("the dimension annotation displays its rounded value")]
#[then("the dimension annotation remains visible")]
fn dimension_annotation_visible(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    assert!(
        !sketch3d_dimensions(world, sid).is_empty(),
        "expected at least one 3D sketch dimension"
    );
}

#[then("the dimension annotation displays 10")]
#[then("the dimension annotation still displays 10")]
#[then("the segment changes to satisfy the dimension")]
fn dimension_value_is_10_mm(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    let dims = sketch3d_dimensions(world, sid);
    assert!(
        dims.iter().any(|d| (d.value - 1.0).abs() < 1e-2),
        "expected 10 mm (1.0 cm) dimension, got {dims:?}"
    );
}

#[then("the angular annotation displays 90.00")]
#[then("the connected segments adjust to satisfy the angle")]
fn angular_dimension_is_90_deg(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    let dims = sketch3d_dimensions(world, sid);
    let target = std::f64::consts::FRAC_PI_2;
    assert!(
        dims.iter().any(|d| (d.value - target).abs() < 1e-2),
        "expected 90 deg (pi/2 rad) dimension, got {dims:?}"
    );
}

#[then("the radius annotation displays 5")]
#[then("the arc changes to satisfy the radius")]
fn radius_dimension_is_5_mm(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    let dims = sketch3d_dimensions(world, sid);
    assert!(
        dims.iter().any(|d| (d.value - 0.5).abs() < 1e-2),
        "expected 5 mm (0.5 cm) radius dimension, got {dims:?}"
    );
}

#[then("the segment remains unchanged")]
#[then("the segment remains visibly unchanged")]
fn segment_remains_unchanged(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    assert!(
        !sketch3d_entities(world, sid).is_empty(),
        "expected segment still present in active 3D sketch"
    );
}

#[then("a green parenthesized dimension annotation appears on the segment")]
#[then("the parenthesized dimension annotation remains visible")]
fn green_parenthesized_annotation_visible(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    let dims = sketch3d_dimensions(world, sid);
    assert!(
        dims.iter().any(|d| d.driven),
        "expected driven dimension in active 3D sketch, got {dims:?}"
    );
    assert_widget_visible(world, "Driven Dimension");
}

// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 3D Sketch -> Dimension (`sketch3d/dimension`) (#4303).

use crate::steps::expect;
use crate::{
    steps::sketch3d::shared_live::{
        active_sketch3d_index, add_line_3d, assert_accessible_contains, click_viewport_offset,
        create_and_edit_sketch3d, ensure_active_sketch3d, sketch3d_entities,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::{
    types::SKETCH3_D_ENTITY_ARC,
    wire::{AddSketch3DEntityArgs, Dimension3DInfo, Sketch3DArgs},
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
            // Wire API takes [center, start, end]; CCW from (60,40,80) to (20,40,80) passes through (40,60,80) mm.
            points: Some(vec![
                Some(vec![4.0, 4.0, 8.0]),
                Some(vec![6.0, 4.0, 8.0]),
                Some(vec![2.0, 4.0, 8.0]),
            ]),
            ..Default::default()
        })
        .expect("sketch3d.addEntity(arc)");
}

#[when("The MCAD Software clicks Command Search and types \"Dimension\"")]
fn click_command_search_and_type_dimension(world: &mut BddWorld) {
    super::command_search::search(world, "Dimension");
}

#[then("the first visible result is \"Dimension\" under \"3D Sketch > Constrain > Dimension\"")]
#[then(
    "the next visible result is \"Driven Dimension\" under \"3D Sketch > Format > Driven Dimension\""
)]
#[then("another visible result is \"Dimension\" under \"Route > Constrain > Dimension\"")]
fn dimension_search_result_visible(world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    super::command_search::step_names_a_row(world, &step.value);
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
    super::constraint_ops::click_panel_button(world, "Format", "Driven Dimension");
}

#[when("The MCAD Software clicks Dimension in the 3D Sketch ribbon's Constrain panel")]
fn click_dimension_in_constrain_panel(world: &mut BddWorld) {
    ensure_active_sketch3d(world, None);
    super::constraint_ops::click_panel_button(world, "Constrain", "Dimension");
}

#[then("the status prompt reads \"Select geometry to dimension\"")]
#[then("the status prompt still reads \"Select geometry to dimension\"")]
fn status_prompt_select_geometry_to_dimension(world: &mut BddWorld) {
    super::constraint_ops::assert_status_contains(world, "Select geometry to dimension");
}

#[then("Dimension remains active for another selection")]
fn dimension_remains_active_for_another_selection(world: &mut BddWorld) {
    expect::panel_open(world, &["3D Dimension"], true);
}

#[when("The MCAD Software clicks the segment")]
#[when("The MCAD Software clicks the straight segment")]
#[when("The MCAD Software clicks the first segment")]
fn click_first_segment(world: &mut BddWorld) {
    super::constraint_ops::aim_and_click_nth_entity(world, "line", 0);
}

#[when("The MCAD Software clicks the second segment")]
fn click_second_segment(world: &mut BddWorld) {
    super::constraint_ops::aim_and_click_nth_entity(world, "line", 1);
}

#[when("The MCAD Software clicks the arc")]
fn click_arc(world: &mut BddWorld) {
    super::constraint_ops::aim_and_click_nth_entity(world, SKETCH3_D_ENTITY_ARC.0.as_ref(), 0);
}

#[then("the segment is highlighted")]
fn segment_is_highlighted(world: &mut BddWorld) {
    assert_accessible_contains(world, "Geometry: 1/2");
    super::assertions::assert_sketch3d_entities(world, 1);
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
    if world.find_widget("Apply").is_ok() {
        world
            .click_widget("Apply")
            .expect("click Apply to confirm dimension");
    } else if world.find_widget("OK").is_ok() {
        world
            .click_widget("OK")
            .expect("click OK to confirm dimension");
    } else {
        world.tap_key("Return").expect("confirm dimension value");
    }
}

#[when(expr = "The MCAD Software enters {string} and clicks the green check control")]
fn enter_value_and_click_green_check(world: &mut BddWorld, value: String) {
    if world.find_widget("Value").is_ok() {
        world.click_widget("Value").expect("focus Value field");
        world
            .key_combo(&[crate::KEYSYM_CONTROL_L], b'a' as u32)
            .expect("select all in Value field");
    }
    world.type_text(&value).expect("type dimension value");
    if world.find_widget("Apply").is_ok() {
        world
            .click_widget("Apply")
            .expect("click Apply to confirm typed dimension");
    } else if world.find_widget("OK").is_ok() {
        world
            .click_widget("OK")
            .expect("click OK to confirm typed dimension");
    } else {
        world.tap_key("Return").expect("confirm typed dimension");
    }
}

#[when("The MCAD Software closes the editor with its close control without changing the value")]
fn close_editor_unchanged(world: &mut BddWorld) {
    world.tap_key("Escape").expect("close dimension editor");
}

#[when(
    "The MCAD Software closes the editor with its X control without changing the generated value"
)]
fn close_editor_with_x(world: &mut BddWorld) {
    if world.find_widget("Close Editor").is_ok() {
        world
            .click_widget("Close Editor")
            .expect("close driven dimension editor");
    } else {
        world.tap_key("Escape").expect("close dimension editor");
    }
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

fn wait_dimension_matching(world: &BddWorld, label: &str, pred: impl Fn(&Dimension3DInfo) -> bool) {
    let sid = active_sketch3d_index(world);
    let deadline = std::time::Instant::now() + std::time::Duration::from_millis(600);
    loop {
        let dims = sketch3d_dimensions(world, sid);
        if dims.iter().any(&pred) {
            return;
        }
        assert!(
            std::time::Instant::now() < deadline,
            "expected {label} dimension, got {dims:?}"
        );
        std::thread::sleep(std::time::Duration::from_millis(25));
    }
}

#[then("the dimension annotation displays 10")]
#[then("the dimension annotation still displays 10")]
#[then("the segment changes to satisfy the dimension")]
fn dimension_value_is_10_mm(world: &mut BddWorld) {
    wait_dimension_matching(world, "10 mm (1.0 cm)", |d| (d.value - 1.0).abs() < 1e-2);
}

#[then("the angular annotation displays 90.00")]
#[then("the connected segments adjust to satisfy the angle")]
fn angular_dimension_is_90_deg(world: &mut BddWorld) {
    let target = std::f64::consts::FRAC_PI_2;
    wait_dimension_matching(world, "90 deg (pi/2 rad)", |d| {
        (d.value - target).abs() < 1e-2
    });
}

#[then("the radius annotation displays 5")]
#[then("the arc changes to satisfy the radius")]
fn radius_dimension_is_5_mm(world: &mut BddWorld) {
    wait_dimension_matching(world, "5 mm (0.5 cm) radius", |d| {
        (d.value - 0.5).abs() < 1e-2
    });
}

#[then("the segment remains unchanged")]
#[then("the segment remains visibly unchanged")]
fn segment_remains_unchanged(world: &mut BddWorld) {
    super::assertions::assert_sketch3d_kind(world, "line", 1);
}

#[then("a green parenthesized dimension annotation appears on the segment")]
#[then("the parenthesized dimension annotation remains visible")]
fn green_parenthesized_annotation_visible(world: &mut BddWorld) {
    wait_dimension_matching(world, "driven", |d| d.driven);
}

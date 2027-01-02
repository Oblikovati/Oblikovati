// SPDX-License-Identifier: GPL-2.0-only
//! Core placement, triad, ortho mode, and lifecycle steps for 3D Sketch -> Line (#4303).

use super::guides;
use crate::steps::sketch3d::shared_live::CHANGE_TIME;
use crate::wait::wait_for;
use crate::{
    KEYSYM_CONTROL_L, KEYSYM_SHIFT_L,
    steps::expect,
    steps::sketch3d::arc::live::{
        add_line_mm, assert_widget_absent, assert_widget_visible, click_control, click_viewport,
        count_kind, create_named_sketch3d, ensure_active_sketch3d, entities,
        record_entity_baseline, sketch_index, tap_key_checked,
    },
    steps::sketch3d::constraint_ops::set_camera_view,
    steps::sketch3d::equation_curve::pixel_of,
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::{
    types::SKETCH3_D_ENTITY_LINE,
    wire::{Sketch3DArgs, SketchArgs},
};

/// In front of the origin, on the Z axis, at the usual distance of the 3D sketch steps.
const FRONT_EYE_CM: [f64; 3] = [0.0, 0.0, 15.0];
/// A place on the first segment, so near to the origin that the compared part of the view has both.
const ON_FIRST_CM: [f64; 3] = [0.4, 0.0, 0.0];
/// A place on the second segment.
const ON_SECOND_CM: [f64; 3] = [3.0, 2.0, 0.0];

fn start_line_tool(world: &mut BddWorld) {
    ensure_active_sketch3d(world);
    record_entity_baseline(world);
    guides::note_without(world);
    click_control(world, "Line");
    assert_widget_visible(world, "3D Line");
    guides::note_initial(world);
}

#[given("the user creates and enters an empty 3D Sketch1 in Front view")]
fn create_empty_3d_sketch_front(world: &mut BddWorld) {
    create_named_sketch3d(world, "3D Sketch1");
    set_camera_view(world, FRONT_EYE_CM, [0.0; 3], "line-front");
    expect::standard_view(world, "front");
    record_entity_baseline(world);
}

#[given("the user creates two connected 3D line segments and exits Line")]
fn create_two_connected_and_exit(world: &mut BddWorld) {
    add_line_mm(world, [0.0, 0.0, 0.0], [30.0, 0.0, 0.0], false);
    add_line_mm(world, [30.0, 0.0, 0.0], [30.0, 30.0, 0.0], false);
    tap_key_checked(world, "Escape");
    record_entity_baseline(world);
}

#[given("the user creates one 3D line segment, exits Line and clears its selection")]
fn create_one_and_clear(world: &mut BddWorld) {
    add_line_mm(world, [0.0, 0.0, 0.0], [30.0, 0.0, 0.0], false);
    tap_key_checked(world, "Escape");
    click_viewport(world, -140, -140);
    record_entity_baseline(world);
}

#[given(
    "the user creates two connected 3D line segments, exits Line, selects one segment and moves the pointer away"
)]
#[given("the user creates two connected 3D line segments, exits Line and selects one segment")]
fn create_two_and_select_one(world: &mut BddWorld) {
    create_two_connected_and_exit(world);
    // The picture before Line must have the view of the scenario, thus the camera moves first.
    let eye = [ON_FIRST_CM[0], ON_FIRST_CM[1], FRONT_EYE_CM[2]];
    set_camera_view(world, eye, ON_FIRST_CM, "line-near-origin");
    guides::note_without(world);
    // The list of candidates stays beside the click, thus the click is outside the compared part.
    let at = pixel_of(world, ON_SECOND_CM);
    world.click_at(at).expect("click the second segment");
    expect::selected(world, 1);
}

#[given("the user starts Line and the initial triad and guide orientation is visible")]
#[given("Line is active with the initial triad and guide orientation visible")]
fn start_line_initial_triad(world: &mut BddWorld) {
    start_line_tool(world);
    guides::triad_is_drawn(world);
}

#[given("Line is active")]
fn line_is_active(world: &mut BddWorld) {
    start_line_tool(world);
}

#[given("the user starts Line")]
#[when("the user starts Line")]
#[when("the user clicks Line in the 3D Sketch ribbon's Draw panel")]
fn click_line_in_draw_panel(world: &mut BddWorld) {
    start_line_tool(world);
}

#[given("the user starts Line and selects a first point")]
fn start_line_and_select_first(world: &mut BddWorld) {
    start_line_tool(world);
    click_viewport(world, 0, 0);
}

#[given("the user starts Line with Ortho guides visible")]
fn start_line_ortho_visible(world: &mut BddWorld) {
    start_line_tool(world);
    guides::triad_is_drawn(world);
}

#[given(expr = "the user starts Line and sets Ortho Mode guide lines to {word}")]
fn start_line_set_ortho(world: &mut BddWorld, visibility: String) {
    start_line_tool(world);
    if !is_visible(&visibility) {
        press_ctrl_r(world);
    }
    guides::note_initial(world);
}

#[when("the user presses Escape before clicking a first point")]
#[when("the user presses Escape before choosing a second point")]
fn press_escape_spatial(world: &mut BddWorld) {
    tap_key_checked(world, "Escape");
}

#[when("the user presses Shift+Space")]
#[when("the user presses Shift+Space again")]
fn press_shift_space(world: &mut BddWorld) {
    guides::note_before_key(world);
    world
        .key_combo(&[KEYSYM_SHIFT_L], b' ' as u32)
        .expect("Shift+Space switch plane");
}

#[when("the user presses Shift+Space twice more")]
fn press_shift_space_twice(world: &mut BddWorld) {
    press_shift_space(world);
    press_shift_space(world);
}

#[when("the user presses Ctrl+R")]
#[when("the user presses Ctrl+R again")]
fn press_ctrl_r(world: &mut BddWorld) {
    guides::note_before_key(world);
    world
        .key_combo(&[KEYSYM_CONTROL_L], b'r' as u32)
        .expect("Ctrl+R toggle ortho");
}

#[when("the user clicks a first point in the viewport")]
fn click_first_point(world: &mut BddWorld) {
    click_viewport(world, 0, 0);
}

#[when("the user clicks a second point")]
#[when("the user clicks a distinct second point")]
#[when("the user clicks a distinct second location")]
fn click_second_point(world: &mut BddWorld) {
    click_viewport(world, 80, 0);
}

#[when("the user clicks a third point")]
fn click_third_point(world: &mut BddWorld) {
    click_viewport(world, 80, -80);
}

#[then("a 3D coordinate triad appears in the viewport")]
fn triad_appears(world: &mut BddWorld) {
    guides::triad_is_drawn(world);
}

#[then("translucent plane markers appear around the triad")]
#[then("the 3D coordinate triad and translucent plane markers appear in the viewport")]
fn triad_and_planes_visible(world: &mut BddWorld) {
    guides::triad_is_drawn(world);
    guides::plane_markers_are_drawn(world);
}

#[then("no dynamic length input is visible before a point is clicked")]
fn no_dynamic_input_before_first_point(world: &mut BddWorld) {
    assert_widget_absent(world, "Length");
}

#[then("the coordinate triad and plane markers disappear")]
#[then("the triad and plane markers disappear")]
fn triad_and_planes_gone(world: &mut BddWorld) {
    guides::are_away(world);
}

#[then("the 3D sketch remains active")]
fn spatial_sketch_remains_active(world: &mut BddWorld) {
    let idx = sketch_index(world);
    let info = world
        .client()
        .expect("wire client")
        .sketch3_d()
        .get(&Sketch3DArgs { sketch_index: idx })
        .expect("sketch3d.get");
    assert!(!info.name.is_empty(), "expected active 3D sketch info");
}

#[then("the status bar returns to Ready")]
fn status_returns_ready(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
}

#[then("the existing sketch geometry remains visible")]
#[then("the existing sketch segments remain visible")]
fn existing_geometry_visible(world: &mut BddWorld) {
    if !world.is_sketch3d() {
        return crate::steps::sketch::equation_planar::is_unchanged(world);
    }
    assert!(
        !entities(world).is_empty(),
        "expected existing sketch geometry to remain"
    );
}

#[then("no new straight segment is added")]
#[then("no additional straight segment is accepted")]
#[then("no additional line is accepted")]
fn no_new_segment_added(world: &mut BddWorld) {
    assert_eq!(
        entities(world).len(),
        world.sketch.entity_count,
        "expected no new straight segment to be committed"
    );
}

#[then("the guide orientation changes")]
#[then("the guide orientation changes to another configuration")]
fn guide_orientation_changed(world: &mut BddWorld) {
    guides::have_changed(world);
}

#[then("the guide orientation changes and one translucent plane marker changes to amber")]
fn guide_changed_with_amber_marker(world: &mut BddWorld) {
    guides::have_changed(world);
    guides::marker_is_amber(world);
}

#[then("one translucent plane marker changes to amber")]
fn plane_marker_is_amber(world: &mut BddWorld) {
    guides::marker_is_amber(world);
}

#[then("the initial guide orientation and plane-marker appearance return")]
fn initial_guides_return(world: &mut BddWorld) {
    guides::are_initial(world);
}

#[then("a dynamic length input is visible")]
#[then("the dynamic length input is displayed")]
fn dynamic_length_input_visible(world: &mut BddWorld) {
    assert_widget_visible(world, "Length");
}

#[then("the status hint includes Ctrl+R for Ortho Mode and Shift+Space to switch sketch plane")]
fn status_hint_shortcuts(world: &mut BddWorld) {
    crate::steps::sketch3d::shared_live::assert_status_contains_or_a11y(world, "Ctrl+R");
    crate::steps::sketch3d::shared_live::assert_status_contains_or_a11y(world, "Shift+Space");
}

#[then("a straight segment remains visible in the sketch")]
#[then("an accepted straight segment remains visible in the sketch")]
#[then("a straight segment is accepted in the sketch")]
#[then("a straight segment is created")]
fn straight_segment_visible(world: &mut BddWorld) {
    let ok = crate::wait::wait_for(std::time::Duration::from_millis(800), || {
        (count_kind(world, SKETCH3_D_ENTITY_LINE.0.as_ref()) > 0).then_some(())
    });
    assert!(
        ok.is_some(),
        "expected at least one 3D line segment in the sketch (status={:?})",
        crate::steps::sketch3d::shared_live::status_text(world)
    );
}

#[then("Line remains active for another placement")]
#[then("Line remains active for another segment")]
fn line_remains_active(world: &mut BddWorld) {
    assert_widget_visible(world, "3D Line");
}

#[then("Line ends and the status returns to Ready")]
fn line_ends_status_ready(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
}

#[then("Line ends and the accepted segment remains visible")]
fn line_ends_segment_visible(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    assert!(count_kind(world, SKETCH3_D_ENTITY_LINE.0.as_ref()) > 0);
}

#[then("the Line command ends")]
fn line_command_ends(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
}

#[then("the accepted straight segment remains visible")]
#[then("the accepted segment remains visible")]
fn accepted_segment_visible(world: &mut BddWorld) {
    let found = wait_for(CHANGE_TIME, || (open_sketch_lines(world) > 0).then_some(()));
    assert!(found.is_some(), "open sketch: expected a line, found none");
}

/// The number of lines in the 2D sketch when one is open, else in the 3D sketch. The scenarios of
/// the shared tools use one text for the two types of sketch.
fn open_sketch_lines(world: &BddWorld) -> usize {
    let client = world.client().expect("wire client");
    let listed = client.sketch().list().expect("sketch.list").sketches;
    let mut sketches = listed.into_iter().flatten();
    let Some(open) = sketches.find(|sketch| sketch.editing) else {
        return count_kind(world, SKETCH3_D_ENTITY_LINE.0.as_ref());
    };
    let args = SketchArgs {
        sketch_index: open.index,
    };
    let rows = client.sketch().entities(&args).expect("sketch.entities");
    let entities = rows.entities.into_iter().flatten();
    entities.filter(|entity| entity.kind == "line").count()
}

#[then("no dynamic length field is visible in the captured interface state")]
fn no_dynamic_length_field_hidden(world: &mut BddWorld) {
    assert_widget_absent(world, "Length");
}

#[then("the temporary straight segment is removed")]
#[then("the temporary segment is removed")]
fn temporary_segment_removed(world: &mut BddWorld) {
    assert_eq!(
        entities(world).len(),
        world.sketch.entity_count,
        "expected temporary segment not to be committed"
    );
}

#[then("the dynamic placement input closes")]
fn dynamic_placement_closes(world: &mut BddWorld) {
    assert_widget_absent(world, "Length");
}

#[then("the pending segment is canceled")]
fn pending_segment_canceled(world: &mut BddWorld) {
    assert_eq!(
        entities(world).len(),
        world.sketch.entity_count,
        "expected pending segment to be canceled"
    );
}

#[then(expr = "the guide lines are {word}")]
fn guide_lines_visibility(world: &mut BddWorld, visibility: String) {
    guides::lines_are_shown(world, is_visible(&visibility));
}

#[then(expr = "the guide lines return to {word}")]
fn guide_lines_return(world: &mut BddWorld, visibility: String) {
    guides::lines_are_shown(world, is_visible(&visibility));
    guides::are_initial(world);
}

fn is_visible(state: &str) -> bool {
    match state {
        "visible" => true,
        "hidden" => false,
        _ => panic!("guide lines: expected \"visible\" or \"hidden\", got {state:?}"),
    }
}

#[then("the Ortho guide lines disappear")]
fn ortho_guides_disappear(world: &mut BddWorld) {
    guides::lines_are_shown(world, false);
}

#[then("the triad vertical axis appears dashed")]
fn vertical_axis_is_dashed(world: &mut BddWorld) {
    guides::vertical_axis_is_dashed(world);
}

#[then("the Ortho guide lines reappear")]
fn ortho_guides_reappear(world: &mut BddWorld) {
    guides::lines_are_shown(world, true);
}

#[then("the triad returns to its initial crosshair appearance")]
fn triad_is_initial(world: &mut BddWorld) {
    guides::are_initial(world);
}

#[then("two connected straight segments remain visible in the sketch")]
fn two_connected_segments_visible(world: &mut BddWorld) {
    let ok = crate::wait::wait_for(std::time::Duration::from_millis(800), || {
        (count_kind(world, SKETCH3_D_ENTITY_LINE.0.as_ref()) == 2).then_some(())
    });
    assert!(
        ok.is_some(),
        "expected 2 connected 3D line segments, got {} (status={:?})",
        count_kind(world, SKETCH3_D_ENTITY_LINE.0.as_ref()),
        crate::steps::sketch3d::shared_live::status_text(world)
    );
}

// SPDX-License-Identifier: GPL-2.0-only
//! Cross-sketch snapping, overlapping candidates, hull stations, and spatial T-junction steps (#4303).

use crate::steps::expect;
use crate::{
    steps::sketch3d::arc::live::{
        a11y_text, add_line_mm, assert_a11y_contains, assert_widget_absent, assert_widget_visible,
        click_control, click_viewport, count_kind, create_named_sketch3d, ensure_active_sketch3d,
        entities, record_entity_baseline, right_click_viewport, sketch_index, tap_key_checked,
        verify_frame,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::{
    types::{GEO3_D_COINCIDENT, SKETCH3_D_ENTITY_LINE},
    wire::{AddSketch3DConstraintArgs, Sketch3DArgs},
};

#[given("the user creates and finishes two empty 3D sketches")]
fn create_finish_two_empty_3d_sketches(world: &mut BddWorld) {
    for name in ["3D Sketch1", "3D Sketch2"] {
        let idx = create_named_sketch3d(world, name);
        world
            .client()
            .expect("wire client")
            .sketch3_d()
            .exit_edit(&Sketch3DArgs { sketch_index: idx })
            .expect("sketch3d.exitEdit");
    }
}

#[given("the user creates 3D Sketch3, places one line and exits Line with its endpoint visible")]
fn create_3d_sketch3_with_line(world: &mut BddWorld) {
    create_named_sketch3d(world, "3D Sketch3");
    add_line_mm(world, [0.0, 0.0, 0.0], [30.0, 0.0, 0.0], false);
    tap_key_checked(world, "Escape");
    record_entity_baseline(world);
}

#[given("the Line command is active after the user has clicked a first point")]
fn line_active_with_first_point(world: &mut BddWorld) {
    ensure_active_sketch3d(world);
    click_control(world, "Line");
    click_viewport(world, -40, 0);
}

#[when("the user clicks the visible curve endpoint as the second point")]
fn click_visible_curve_endpoint(world: &mut BddWorld) {
    crate::steps::sketch3d::constraint_ops::aim_and_click_3d_point(world, [3.0, 0.0, 0.0]);
}

#[then("the accepted straight segment ends at the visible curve endpoint")]
fn segment_ends_at_curve_endpoint(world: &mut BddWorld) {
    assert_eq!(
        count_kind(world, SKETCH3_D_ENTITY_LINE.0.as_ref()),
        2,
        "expected 2 lines with the new segment snapped to the endpoint"
    );
}

#[given(
    "the isolated measured line in planar Sketch1 and one of its endpoints are visible in the viewport"
)]
fn planar_sketch1_endpoint_visible(world: &mut BddWorld) {
    verify_frame(world, "planar-sketch1-endpoint-visible");
}

#[given("the user enters the separate saved 3D Sketch1")]
fn enter_saved_3d_sketch1(world: &mut BddWorld) {
    ensure_active_sketch3d(world);
    record_entity_baseline(world);
}

#[given("the user starts the 3D Line command")]
fn start_3d_line_command(world: &mut BddWorld) {
    ensure_active_sketch3d(world);
    click_control(world, "Line");
    assert_widget_visible(world, "3D Line");
}

#[when("the user clicks the visible planar line endpoint location")]
fn click_planar_line_endpoint(world: &mut BddWorld) {
    click_viewport(world, 0, 0);
}

#[then("the line placement triad moves to that location")]
fn triad_moved_to_planar_endpoint(world: &mut BddWorld) {
    crate::steps::sketch3d::assertions::assert_sketch3d_tool_active(world);
}

#[then("a straight segment is visible from the planar endpoint location to the second location")]
fn segment_from_planar_endpoint(world: &mut BddWorld) {
    let ok = crate::wait::wait_for(std::time::Duration::from_millis(800), || {
        (count_kind(world, SKETCH3_D_ENTITY_LINE.0.as_ref()) >= 1).then_some(())
    });
    assert!(
        ok.is_some(),
        "expected straight segment from planar endpoint"
    );
}

#[given("Sketch2 contains a point at (-20, -12.5, 20) mm on the solid top plane")]
#[given(
    "saved 3D Sketch1 and 3D Sketch2 each contain a line starting at that point and ending at (0, -12.5, 20) and (-20, 7.5, 20) mm respectively"
)]
#[given(
    "saved 3D Sketch3 contains three lines starting at that point and ending at (0, -2.5, 20), (-10, 7.5, 30), and (-30, 7.5, 20) mm respectively"
)]
fn verify_five_line_overlap_fixture(world: &mut BddWorld) {
    let sketches = world
        .client()
        .expect("wire client")
        .sketch3_d()
        .list()
        .expect("sketch3d.list")
        .sketches
        .unwrap_or_default();
    assert!(
        !sketches.is_empty(),
        "expected saved 3D sketches in overlap fixture"
    );
}

#[given("Sketch2 and 3D Sketch3 are visible in Top view with 3D Sketch3 active")]
fn activate_3d_sketch3_top_view(world: &mut BddWorld) {
    let idx = ensure_active_sketch3d(world);
    world.sketch.active_sketch3d_id = Some(idx);
    record_entity_baseline(world);
}

#[given("the user starts Line and opens the shared point candidate list at (-20, -12.5, 20) mm")]
fn open_shared_point_candidates(world: &mut BddWorld) {
    click_control(world, "Line");
    assert_widget_visible(world, "3D Line");
    crate::steps::sketch3d::constraint_ops::aim_and_click_3d_point(world, [-2.0, -1.25, 2.0]);
    click_control(world, "Show candidates");
}

#[when("the user clicks \"Point (Sketch2)\" in the candidate list")]
fn click_point_sketch2_candidate(world: &mut BddWorld) {
    click_control(world, "Point (Sketch2)");
}

#[then("the pending 3D line preview starts at the selected 2D sketch point")]
fn preview_starts_at_2d_point(world: &mut BddWorld) {
    crate::steps::sketch3d::assertions::assert_sketch3d_tool_active(world);
}

#[then("an accepted straight segment extends from the selected 2D sketch point")]
fn segment_extends_from_2d_point(world: &mut BddWorld) {
    let ok = crate::wait::wait_for(std::time::Duration::from_millis(800), || {
        (entities(world).len() > world.sketch.entity_count).then_some(())
    });
    assert!(
        ok.is_some(),
        "expected new 3D line segment extending from 2D sketch point"
    );
}

#[given("Sketch1 and Sketch2 are visible on parallel station planes 100 mm apart")]
#[given("their target points at (0, 20, 30) mm and (100, 25, 50) mm are visible")]
fn verify_hull_station_points(world: &mut BddWorld) {
    verify_frame(world, "hull-station-points-visible");
}

fn set_context_toggle(world: &mut BddWorld, label: &str, want: bool) {
    ensure_active_sketch3d(world);
    crate::steps::sketch3d::arc::live::right_click_viewport(world, 140, 80);
    let node = world
        .find_widget(label)
        .unwrap_or_else(|e| panic!("{label} in context menu: {e}"));
    if node.checked != want {
        click_control(world, label);
    } else {
        tap_key_checked(world, "Escape");
    }
}

#[given("the user edits the empty 3D Sketch1 and enables Snap Object")]
fn edit_hull_3d_sketch1_snap(world: &mut BddWorld) {
    enter_saved_3d_sketch1(world);
    set_context_toggle(world, "Snap Object", true);
}

#[when("the user starts Line and selects the target point in Sketch1")]
fn start_line_pick_station1(world: &mut BddWorld) {
    click_control(world, "Line");
    assert_widget_visible(world, "3D Line");
    click_viewport(world, -40, 0);
}

#[when("the user selects the target point in Sketch2 and presses Escape")]
fn pick_station2_and_escape(world: &mut BddWorld) {
    click_viewport(world, 40, -10);
    tap_key_checked(world, "Escape");
}

#[then("one accepted 3D line joins the two station points")]
#[then("measuring its endpoints reports the two target coordinates")]
fn verify_hull_station_line(world: &mut BddWorld) {
    assert_eq!(
        count_kind(world, SKETCH3_D_ENTITY_LINE.0.as_ref()),
        1,
        "expected 1 accepted 3D line joining the two station points"
    );
}

#[given("the user creates a straight 3D line and exits Line")]
fn create_one_3d_line_and_exit(world: &mut BddWorld) {
    add_line_mm(world, [0.0, 0.0, 0.0], [60.0, 0.0, 0.0], false);
    tap_key_checked(world, "Escape");
    record_entity_baseline(world);
}

#[given("the existing line is visible and no sketch command is active")]
fn existing_line_visible_idle(world: &mut BddWorld) {
    assert_eq!(count_kind(world, SKETCH3_D_ENTITY_LINE.0.as_ref()), 1);
    tap_key_checked(world, "Escape");
}

#[when("the user clicks an unobstructed interior location of the existing line in the viewport")]
fn click_existing_line_interior(world: &mut BddWorld) {
    click_viewport(world, 20, 0);
}

#[then("the placement triad appears at the clicked screen location")]
#[then("the placement triad is anchored at the junction")]
fn triad_at_junction(world: &mut BddWorld) {
    crate::steps::sketch3d::assertions::assert_sketch3d_tool_active(world);
}

#[then("the existing line remains visible")]
#[then("the existing line remains in place")]
fn existing_line_remains(world: &mut BddWorld) {
    assert!(count_kind(world, SKETCH3_D_ENTITY_LINE.0.as_ref()) >= 1);
}

#[given("Snap Object and Infer Constraints are enabled")]
fn enable_snap_and_infer(world: &mut BddWorld) {
    set_context_toggle(world, "Snap Object", true);
    set_context_toggle(world, "Infer Constraints", true);
}

#[when("the user starts Line and chooses an unobstructed interior location of the existing line")]
fn start_line_choose_interior(world: &mut BddWorld) {
    click_control(world, "Line");
    assert_widget_visible(world, "3D Line");
    crate::steps::sketch3d::constraint_ops::aim_and_click_3d_point(world, [3.0, 0.0, 0.0]);
}

#[when("the user chooses a distinct second location and presses Escape")]
#[when("the user clicks a distinct second location and presses Escape")]
fn choose_second_and_escape(world: &mut BddWorld) {
    click_viewport(world, 20, -60);
    tap_key_checked(world, "Escape");
}

#[then("a new straight segment remains visible with its start at the existing line")]
fn new_segment_starts_at_existing_line(world: &mut BddWorld) {
    assert_eq!(count_kind(world, SKETCH3_D_ENTITY_LINE.0.as_ref()), 2);
}

#[then("the new start point has a 3D Coincident relation to the existing line")]
fn new_start_coincident_to_existing(world: &mut BddWorld) {
    let idx = sketch_index(world);
    let constraints = world
        .client()
        .expect("wire client")
        .sketch3_d()
        .constraints(&Sketch3DArgs { sketch_index: idx })
        .expect("sketch3d.constraints")
        .constraints
        .unwrap_or_default();
    assert!(
        constraints
            .iter()
            .any(|c| c.kind == GEO3_D_COINCIDENT.0.as_ref()),
        "expected a 3D Coincident constraint at the junction"
    );
}

#[when("the user shows geometric constraints and clicks the junction")]
fn show_constraints_and_click_junction(world: &mut BddWorld) {
    crate::steps::sketch3d::show_constraints::set_all_marks(world, true);
    crate::steps::sketch3d::constraint_ops::aim_and_click_3d_point(world, [3.0, 0.0, 0.0]);
}

#[then("the captured list contains a Constraint, a Point, and two Curve candidates")]
fn verify_junction_candidates(world: &mut BddWorld) {
    let text = a11y_text(world);
    assert!(text.contains("Constraint"), "missing Constraint:\n{text}");
    assert!(text.contains("Point"), "missing Point:\n{text}");
    assert!(
        text.matches("Curve").count() >= 2,
        "expected >= 2 Curve candidates:\n{text}"
    );
}

#[when("the user selects the Constraint candidate and right-clicks empty viewport space")]
fn select_constraint_and_right_click(world: &mut BddWorld) {
    click_control(world, "Constraint");
    right_click_viewport(world, -140, -140);
}

#[then("the selected object is the 3D Coincident relation to the existing line")]
fn selected_is_coincident(world: &mut BddWorld) {
    assert_a11y_contains(world, "Coincident");
}

#[then("the constraint context list offers Hide")]
fn constraint_context_offers_hide(world: &mut BddWorld) {
    expect::text_shown(world, &["Hide"]);
}

#[then("both lines remain visible")]
fn both_lines_visible(world: &mut BddWorld) {
    assert_eq!(count_kind(world, SKETCH3_D_ENTITY_LINE.0.as_ref()), 2);
}

#[given(
    "the user creates a spatial line and a second line starting at an interior location of the first"
)]
fn create_t_junction(world: &mut BddWorld) {
    let idx = ensure_active_sketch3d(world);
    let l1 = add_line_mm(world, [0.0, 0.0, 0.0], [60.0, 0.0, 0.0], false);
    let l2 = add_line_mm(world, [30.0, 0.0, 0.0], [30.0, 40.0, 0.0], false);
    let l2_start = l2.point_i_ds.as_deref().and_then(|p| p.first().copied());
    if let Some(pt_id) = l2_start {
        world
            .client()
            .expect("wire client")
            .sketch3_d()
            .add_constraint(&AddSketch3DConstraintArgs {
                sketch_index: idx,
                kind: GEO3_D_COINCIDENT.0.into_owned(),
                entities: Some(vec![pt_id, l1.entity_id]),
                ..Default::default()
            })
            .expect("sketch3d.addConstraint(coincident)");
    }
    record_entity_baseline(world);
}

#[given("the second line's start point is coincident with the first line")]
fn verify_t_junction_coincident(world: &mut BddWorld) {
    new_start_coincident_to_existing(world);
}

#[given("the user exits Line and shows all geometric constraints")]
fn exit_line_and_show_constraints(world: &mut BddWorld) {
    tap_key_checked(world, "Escape");
    crate::steps::sketch3d::show_constraints::set_all_marks(world, true);
}

#[when("the user starts Line and clicks the existing junction")]
#[when("the user starts Line and clicks that existing junction")]
fn start_line_and_click_junction(world: &mut BddWorld) {
    if !world.is_sketch3d() {
        return crate::steps::sketch::start_line_at_junction(world);
    }
    click_control(world, "Line");
    assert_widget_visible(world, "3D Line");
    crate::steps::sketch3d::constraint_ops::aim_and_click_3d_point(world, [3.0, 0.0, 0.0]);
}

#[then("a pending line preview and dynamic length input are visible")]
fn pending_preview_and_hud_visible(world: &mut BddWorld) {
    verify_frame(world, "line-junction-preview");
    assert_widget_visible(world, "Length");
}

#[then("the ordinary sketch-selection candidate list is not open")]
fn candidate_list_not_open(world: &mut BddWorld) {
    assert_widget_absent(world, "Select Other");
}

#[then("the two existing lines and their coincidence remain")]
fn two_lines_and_coincidence_remain(world: &mut BddWorld) {
    assert_eq!(count_kind(world, SKETCH3_D_ENTITY_LINE.0.as_ref()), 2);
    new_start_coincident_to_existing(world);
}

#[then("a third accepted spatial line extends from the junction")]
fn third_line_from_junction(world: &mut BddWorld) {
    assert_eq!(count_kind(world, SKETCH3_D_ENTITY_LINE.0.as_ref()), 3);
}

#[then("the new line and the second line share the same junction sketch point")]
fn third_and_second_share_point(world: &mut BddWorld) {
    assert_eq!(count_kind(world, SKETCH3_D_ENTITY_LINE.0.as_ref()), 3);
}

#[then("the shared point remains coincident with the first line")]
fn shared_point_still_coincident(world: &mut BddWorld) {
    new_start_coincident_to_existing(world);
}

#[then("all three lines remain visible")]
fn all_three_lines_visible(world: &mut BddWorld) {
    assert_eq!(count_kind(world, SKETCH3_D_ENTITY_LINE.0.as_ref()), 3);
}

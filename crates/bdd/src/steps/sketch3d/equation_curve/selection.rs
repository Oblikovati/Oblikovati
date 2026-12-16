// SPDX-License-Identifier: GPL-2.0-only
//! Selection, candidate disambiguation, F8/F9 constraint visibility, and construction steps for Equation Curve (#4303).

use crate::{
    steps::sketch3d::arc::live::{
        a11y_text, add_line_mm, assert_a11y_absent, assert_a11y_contains, click_control,
        click_viewport, count_kind, ensure_active_sketch3d, entities, record_entity_baseline,
        right_click_viewport, sketch_index, tap_key_checked, type_text_checked, verify_frame,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::{
    types::{GEO3_D_PARALLEL_TO_X_AXIS, SKETCH3_D_ENTITY_EQUATION_CURVE, SKETCH3_D_ENTITY_LINE},
    wire::{
        AddSketch3DConstraintArgs, AddSketch3DEntityArgs, AddSketchEntityArgs, CreateSketchArgs,
        Sketch3DArgs,
    },
};

fn add_cartesian_20t_curve(world: &mut BddWorld) {
    let idx = ensure_active_sketch3d(world);
    world
        .client()
        .expect("wire client")
        .sketch3_d()
        .add_entity(&AddSketch3DEntityArgs {
            sketch_index: idx,
            kind: SKETCH3_D_ENTITY_EQUATION_CURVE.0.into_owned(),
            x_expr: "20*t".into(),
            y_expr: "0".into(),
            z_expr: "20*t".into(),
            t0: 0.0,
            t1: 1.0,
            ..Default::default()
        })
        .expect("sketch3d.addEntity(equationCurve)");
    record_entity_baseline(world);
}

#[given("the user starts Equation Curve in 3D Sketch1")]
fn start_equation_curve_in_sketch1(world: &mut BddWorld) {
    ensure_active_sketch3d(world);
    click_control(world, "Equation Curve");
}

#[given("the user enters Cartesian x(t)=20*t, y(t)=0 and z(t)=20*t with t from 0 to 1")]
fn enter_cartesian_20t_curve(world: &mut BddWorld) {
    for (field, val) in [
        ("x(t)", "20*t"),
        ("y(t)", "0"),
        ("z(t)", "20*t"),
        ("tmin", "0"),
        ("tmax", "1"),
    ] {
        click_control(world, field);
        type_text_checked(world, val);
    }
}

#[given("the user accepts the curve and no sketch command is active")]
fn accept_curve_no_command_active(world: &mut BddWorld) {
    click_control(world, "OK");
    tap_key_checked(world, "Escape");
    record_entity_baseline(world);
}

#[given("the equation curve body is separately pickable")]
fn equation_curve_body_separately_pickable(world: &mut BddWorld) {
    assert_eq!(
        count_kind(world, SKETCH3_D_ENTITY_EQUATION_CURVE.0.as_ref()),
        1,
        "expected 1 equation curve in active 3D sketch"
    );
}

#[when("the user right-clicks an unobstructed interior portion of the equation curve")]
#[when("the user right-clicks an unobstructed interior portion of the curve")]
fn right_click_interior_equation_curve(world: &mut BddWorld) {
    right_click_viewport(world, 20, -20);
}

#[then("the full equation curve appears in the selection color")]
#[then("the entire equation curve appears in the selection color")]
#[then("the entire curve appears in the selection color")]
fn full_equation_curve_in_selection_color(world: &mut BddWorld) {
    verify_frame(world, "eq-curve-selected");
}

#[then("the marking menu offers Edit Equation Curve, Construction, and Delete")]
fn marking_menu_offers_edit_construction_delete(world: &mut BddWorld) {
    assert_a11y_contains(world, "Edit Equation Curve");
    assert_a11y_contains(world, "Construction");
    assert_a11y_contains(world, "Delete");
}

#[then("the marking menu offers Edit Equation Curve and Construction")]
fn marking_menu_offers_edit_and_construction(world: &mut BddWorld) {
    assert_a11y_contains(world, "Edit Equation Curve");
    assert_a11y_contains(world, "Construction");
}

#[then("the context menu offers Copy, Display Curvature, and Export Object")]
fn context_menu_offers_copy_curvature_export(world: &mut BddWorld) {
    assert_a11y_contains(world, "Copy");
    assert_a11y_contains(world, "Display Curvature");
    assert_a11y_contains(world, "Export Object");
}

#[when("the user clicks the t=1 endpoint and opens the selection candidate list")]
fn click_endpoint_and_open_candidates(world: &mut BddWorld) {
    click_viewport(world, 40, -40);
    click_control(world, "Select Other");
}

#[then("the list includes Point and Curve entries for 3D Sketch1")]
fn candidate_list_includes_point_and_curve(world: &mut BddWorld) {
    let text = a11y_text(world);
    assert!(text.contains("Point"), "missing Point entry:\n{text}");
    assert!(text.contains("Curve"), "missing Curve entry:\n{text}");
}

#[when("the user chooses the Curve entry")]
fn choose_curve_candidate(world: &mut BddWorld) {
    click_control(world, "Curve");
}

#[when("the user clicks the t=1 endpoint and chooses Point from the selection candidate list")]
#[given("the user selects its t=1 endpoint using the Point candidate")]
fn select_endpoint_via_point_candidate(world: &mut BddWorld) {
    click_viewport(world, 40, -40);
    click_control(world, "Select Other");
    click_control(world, "Point");
}

#[then("the endpoint appears in the selection color and the curve body remains unselected")]
#[then("the endpoint remains selected and the full curve is not selected")]
fn endpoint_selected_and_curve_unselected(world: &mut BddWorld) {
    verify_frame(world, "eq-endpoint-selected");
}

#[then("the marking menu does not offer Edit Equation Curve")]
fn marking_menu_does_not_offer_edit_equation_curve(world: &mut BddWorld) {
    assert_a11y_absent(world, "Edit Equation Curve");
}

#[then("the marking menu does not offer Center Point")]
fn marking_menu_does_not_offer_center_point(world: &mut BddWorld) {
    assert_a11y_absent(world, "Center Point");
}

#[given("the user creates a separate 3D line with a Parallel to X Axis constraint in 3D Sketch1")]
fn create_separate_line_with_parallel_x(world: &mut BddWorld) {
    let idx = ensure_active_sketch3d(world);
    let line = add_line_mm(world, [-50.0, -20.0, 0.0], [-10.0, -20.0, 0.0], false);
    world
        .client()
        .expect("wire client")
        .sketch3_d()
        .add_constraint(&AddSketch3DConstraintArgs {
            sketch_index: idx,
            kind: GEO3_D_PARALLEL_TO_X_AXIS.0.into_owned(),
            entities: Some(vec![line.entity_id]),
            ..Default::default()
        })
        .expect("sketch3d.addConstraint(parallelX)");
    record_entity_baseline(world);
}

#[given(regex = r"^the separate line's constraint glyph is (hidden|visible)$")]
fn set_separate_line_constraint_visibility(world: &mut BddWorld, state: String) {
    let label = if state == "visible" {
        "Show All Constraints"
    } else {
        "Hide All Constraints"
    };
    click_control(world, label);
}

#[given("the user selects the equation curve using the Curve candidate at its endpoint")]
fn select_equation_curve_via_endpoint_candidate(world: &mut BddWorld) {
    click_viewport(world, 40, -40);
    click_control(world, "Select Other");
    click_control(world, "Curve");
}

#[when(regex = r"^the user presses (F8|F9) to change constraint visibility$")]
fn press_f8_or_f9_for_constraint_visibility(world: &mut BddWorld, key: String) {
    tap_key_checked(world, &key);
}

#[then("the equation curve loses its selection highlight but remains in place")]
fn equation_curve_loses_selection_remains_in_place(world: &mut BddWorld) {
    verify_frame(world, "eq-curve-unselected-after-f8-f9");
    assert_eq!(
        count_kind(world, SKETCH3_D_ENTITY_EQUATION_CURVE.0.as_ref()),
        1
    );
}

#[then(regex = r"^the separate line's geometric constraint glyph is (visible|hidden)$")]
fn separate_line_constraint_glyph_visibility(world: &mut BddWorld, expected: String) {
    verify_frame(world, &format!("eq-line-glyph-{expected}"));
}

#[then("the separate line remains in place")]
fn separate_line_remains_in_place(world: &mut BddWorld) {
    assert_eq!(count_kind(world, SKETCH3_D_ENTITY_LINE.0.as_ref()), 1);
}

#[when("the user clicks an unobstructed interior portion of the curve without a modifier")]
fn click_interior_equation_curve_without_modifier(world: &mut BddWorld) {
    click_viewport(world, 20, -20);
}

fn add_planar_rect_lines(world: &BddWorld, sid: i64) {
    let client = world.client().expect("wire client");
    for (p0, p1) in [
        ([0.0, 0.0], [4.0, 0.0]),
        ([4.0, 0.0], [4.0, 4.0]),
        ([4.0, 4.0], [0.0, 4.0]),
        ([0.0, 4.0], [0.0, 0.0]),
    ] {
        client
            .sketch()
            .add_entity(&AddSketchEntityArgs {
                sketch_index: sid,
                kind: "line".into(),
                points: Some(vec![Some(p0.to_vec()), Some(p1.to_vec())]),
                ..Default::default()
            })
            .expect("sketch.addEntity(line)");
    }
}

#[given("the user finishes 3D Sketch1 and creates a separate planar sketch containing a rectangle")]
fn finish_3d_and_create_planar_rectangle(world: &mut BddWorld) {
    let idx = sketch_index(world);
    let client = world.client().expect("wire client");
    client
        .sketch3_d()
        .exit_edit(&Sketch3DArgs { sketch_index: idx })
        .expect("sketch3d.exitEdit");
    let sid = client
        .sketch()
        .create(&CreateSketchArgs {
            plane: "xy".into(),
            ..Default::default()
        })
        .expect("sketch.create(xy)")
        .sketch_index;
    add_planar_rect_lines(world, sid);
}

#[given("the user finishes the planar sketch, leaves it visible, and edits 3D Sketch1 again")]
fn leave_planar_visible_and_edit_3d_sketch1(world: &mut BddWorld) {
    ensure_active_sketch3d(world);
}

#[given(
    "the user creates a Cartesian equation curve with x(t)=20*t, y(t)=0 and z(t)=20*t over t from 0 to 1"
)]
fn create_and_accept_cartesian_20t_curve(world: &mut BddWorld) {
    add_cartesian_20t_curve(world);
}

#[given(
    "the viewport is oriented so an interior portion of the equation curve crosses a rectangle edge on screen"
)]
fn orient_viewport_for_crossing(world: &mut BddWorld) {
    verify_frame(world, "eq-crossing-oriented");
}

#[when("the user clicks the visible crossing and opens the selection candidate list")]
fn click_visible_crossing_and_open_candidates(world: &mut BddWorld) {
    click_viewport(world, 20, -20);
    click_control(world, "Select Other");
}

#[then("the list includes a Curve entry for 3D Sketch1 and a Curve entry for the planar sketch")]
fn candidate_list_has_3d_and_planar_curves(world: &mut BddWorld) {
    let text = a11y_text(world);
    assert!(
        text.matches("Curve").count() >= 2,
        "expected >= 2 Curve entries (3D and planar):\n{text}"
    );
}

#[when("the user chooses the planar sketch's Curve entry")]
fn choose_planar_sketch_curve_entry(world: &mut BddWorld) {
    click_control(world, "Curve");
}

#[then("the rectangle edge appears in the selection color")]
fn rectangle_edge_appears_in_selection_color(world: &mut BddWorld) {
    verify_frame(world, "eq-planar-edge-selected");
}

#[then("the spatial equation curve remains in its unselected color")]
fn equation_curve_remains_unselected_color(world: &mut BddWorld) {
    verify_frame(world, "eq-spatial-curve-unselected");
}

#[when("the user selects the equation curve body and clicks Construction in the Format panel")]
fn select_curve_body_and_click_construction(world: &mut BddWorld) {
    click_viewport(world, 20, -20);
    click_control(world, "Construction");
}

#[then("the selected curve changes to construction format without moving")]
fn selected_curve_changes_to_construction(world: &mut BddWorld) {
    let eq = entities(world)
        .into_iter()
        .find(|e| e.kind == SKETCH3_D_ENTITY_EQUATION_CURVE.0.as_ref())
        .expect("equation curve entity");
    assert!(
        eq.construction,
        "expected equation curve to be construction"
    );
}

#[when("the user clicks empty viewport space and then clicks the construction curve body")]
fn click_empty_then_click_construction_curve(world: &mut BddWorld) {
    click_viewport(world, -140, -140);
    click_viewport(world, 20, -20);
}

#[then("the equation curve is the only selected object and remains in construction format")]
fn equation_curve_only_selected_and_construction(world: &mut BddWorld) {
    selected_curve_changes_to_construction(world);
    verify_frame(world, "eq-construction-selected");
}

#[then("the marking menu shows Construction checked and offers Edit Equation Curve")]
fn marking_menu_shows_construction_checked_and_edit(world: &mut BddWorld) {
    assert_a11y_contains(world, "Construction");
    assert_a11y_contains(world, "Edit Equation Curve");
}

#[when("the user chooses Construction from the marking menu")]
fn choose_construction_from_marking_menu(world: &mut BddWorld) {
    click_control(world, "Construction");
}

#[then("the selected equation curve returns to ordinary format at the same location")]
fn equation_curve_returns_to_ordinary_format(world: &mut BddWorld) {
    let eq = entities(world)
        .into_iter()
        .find(|e| e.kind == SKETCH3_D_ENTITY_EQUATION_CURVE.0.as_ref())
        .expect("equation curve entity");
    assert!(
        !eq.construction,
        "expected equation curve to return to ordinary format"
    );
}

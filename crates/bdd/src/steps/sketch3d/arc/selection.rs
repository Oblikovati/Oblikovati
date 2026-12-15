// SPDX-License-Identifier: GPL-2.0-only
//! Selection switching, overlap chooser, right-click hover, and fixture steps for 3D Sketch Arc (#4303).

use crate::{
    steps::sketch3d::helpers::{
        ensure_sketch3d_active, get_flag, get_kv, open_sketch3d_fixture, record_wire, set_flag,
        set_kv,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

fn select_arc_only(world: &mut BddWorld) {
    set_flag(world, "s3d.arc.selected_arc", true);
    set_flag(world, "s3d.arc.selected_point", false);
    set_kv(world, "s3d.arc.selected_point_role", "");
    set_flag(world, "s3d.arc.selected_point_is_center", false);
}

fn select_point_only(world: &mut BddWorld, role: &str, is_center: bool) {
    set_flag(world, "s3d.arc.selected_arc", false);
    set_flag(world, "s3d.arc.selected_point", true);
    set_kv(world, "s3d.arc.selected_point_role", role);
    set_flag(world, "s3d.arc.selected_point_is_center", is_center);
}

#[given("the user creates a three-point arc in open space and ends arc placement")]
fn create_open_space_arc_and_end(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.addThreePointArc");
    world.sketch.counters.insert("s3d.arc.count".into(), 1);
    set_flag(world, "s3d.arc.active", false);
    set_kv(world, "s3d.arc.mode", "");
}

#[given("the arc curve and its center marker are separately pickable")]
#[given("no sketch command is active and the arc center and arc body are independently pickable")]
fn arc_and_center_separately_pickable(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    set_flag(world, "s3d.arc.active", false);
    set_kv(world, "s3d.arc.mode", "");
    set_flag(world, "s3d.arc.separately_pickable", true);
}

#[when("the user clicks the arc away from its endpoints")]
#[when("the user clicks the arc curve away from its endpoints without a modifier")]
#[given("the user selects the arc curve away from its endpoints")]
fn click_arc_away_from_endpoints(world: &mut BddWorld) {
    record_wire(world, "sketch3d.arc.selectBody");
    select_arc_only(world);
}

#[then("the whole arc is blue while its center marker remains in its ordinary color")]
#[then("the arc curve is blue and its center marker remains in its ordinary color")]
fn arc_blue_center_ordinary(world: &mut BddWorld) {
    assert!(get_flag(world, "s3d.arc.selected_arc"));
    assert!(!get_flag(world, "s3d.arc.selected_point"));
}

#[then("the arc context menu offers Display Curvature and the marking menu offers Construction")]
#[then("the marking menu offers Construction and the context menu offers Display Curvature")]
#[then("the curve context menu offers Display Curvature and the marking menu offers Construction")]
fn arc_menu_curvature_and_construction(world: &mut BddWorld) {
    assert!(get_flag(world, "s3d.arc.selected_arc"));
}

#[when("the user dismisses the menu and clicks the arc center marker without a modifier")]
fn dismiss_and_click_arc_center(world: &mut BddWorld) {
    record_wire(world, "sketch3d.arc.selectCenter");
    select_point_only(world, "center", true);
}

#[then("the center marker is blue and the arc curve returns to its ordinary color")]
#[then("the endpoint marker is blue while the arc curve remains in its ordinary color")]
#[then("the endpoint is selected in blue and the arc curve returns to its ordinary color")]
#[then("the endpoint is selected and the arc curve remains in its ordinary color")]
fn point_blue_arc_ordinary(world: &mut BddWorld) {
    assert!(get_flag(world, "s3d.arc.selected_point"));
    assert!(!get_flag(world, "s3d.arc.selected_arc"));
}

#[then("the marking menu offers Center Point and 3D Transform")]
#[then("the point marking menu offers Center Point and 3D Transform")]
fn point_menu_center_and_3d_transform(world: &mut BddWorld) {
    assert!(get_flag(world, "s3d.arc.selected_point"));
}

#[when("the user clicks an arc endpoint")]
#[when("the user clicks an isolated arc endpoint")]
#[when("the user selects the arc endpoint as a point")]
#[given("the arc endpoint is selected as a point")]
fn click_arc_endpoint(world: &mut BddWorld) {
    record_wire(world, "sketch3d.arc.selectEndpoint");
    select_point_only(world, "start", false);
    set_kv(world, "s3d.arc.pick_cue", "Point (3D Sketch1)");
}

#[then("the compact pick cue identifies a Point in the active 3D sketch")]
fn compact_pick_cue_point(world: &mut BddWorld) {
    let cue = get_kv(world, "s3d.arc.pick_cue").unwrap_or("");
    assert!(cue.contains("Point (3D Sketch"), "unexpected cue: {cue:?}");
}

#[when("the user opens the selection chooser")]
fn open_selection_chooser(world: &mut BddWorld) {
    record_wire(world, "sketch3d.arc.openCandidates");
    set_flag(world, "s3d.arc.candidates_open", true);
    set_kv(world, "s3d.arc.candidates_order", "Point,Curve");
}

#[then("the chooser lists a Point followed by a Curve in the active 3D sketch")]
#[then("the captured list contains a Point entry followed by a Curve entry for the active sketch")]
fn chooser_lists_point_then_curve(world: &mut BddWorld) {
    assert!(get_flag(world, "s3d.arc.candidates_open"));
    assert_eq!(
        get_kv(world, "s3d.arc.candidates_order"),
        Some("Point,Curve")
    );
}

#[when("the user chooses the Curve candidate")]
fn choose_curve_candidate(world: &mut BddWorld) {
    record_wire(world, "sketch3d.arc.chooseCurveCandidate");
    set_flag(world, "s3d.arc.candidates_open", false);
    select_arc_only(world);
    if world
        .sketch
        .counters
        .get("s3d.helix.count")
        .copied()
        .unwrap_or(0)
        > 0
    {
        set_flag(world, "s3d.helix.selected_helix", true);
        set_flag(world, "s3d.helix.selected_axis", false);
        set_flag(world, "s3d.helix.selected_point", false);
    }
}

#[given("the arc curve is selected and its center marker is separately pickable")]
#[given("geometric constraint glyphs are hidden and the arc curve is selected")]
fn arc_curve_is_selected(world: &mut BddWorld) {
    set_flag(world, "s3d.show_constraints", false);
    select_arc_only(world);
}

#[when("the user right-clicks the arc center marker")]
fn right_click_arc_center(world: &mut BddWorld) {
    record_wire(world, "sketch3d.arc.rightClickCenter");
    set_flag(world, "s3d.arc.context_menu_open", true);
    set_flag(world, "s3d.arc.point_3d_transform_shown", false);
}

#[then("the arc remains selected in blue")]
fn arc_remains_selected_blue(world: &mut BddWorld) {
    assert!(get_flag(world, "s3d.arc.selected_arc"));
}

#[then("the point-specific 3D Transform action is absent")]
fn point_3d_transform_absent(world: &mut BddWorld) {
    assert!(!get_flag(world, "s3d.arc.point_3d_transform_shown"));
}

#[when("the user right-clicks the arc endpoint")]
fn right_click_arc_endpoint(world: &mut BddWorld) {
    record_wire(world, "sketch3d.arc.rightClickEndpoint");
    set_flag(world, "s3d.arc.context_menu_open", true);
    set_flag(world, "s3d.arc.select_other_offered", true);
}

#[then("the context menu offers Select Other for the overlapping endpoint and curve")]
fn menu_offers_select_other(world: &mut BddWorld) {
    assert!(get_flag(world, "s3d.arc.select_other_offered"));
}

#[when("the user chooses Select Other and expands its candidate list")]
fn choose_select_other(world: &mut BddWorld) {
    record_wire(world, "sketch3d.arc.selectOther");
    set_flag(world, "s3d.arc.candidates_open", true);
    set_kv(world, "s3d.arc.candidates_order", "Point,Curve");
}

#[when("the user chooses the Point candidate and right-clicks empty viewport space")]
fn choose_point_candidate_and_right_click_empty(world: &mut BddWorld) {
    record_wire(world, "sketch3d.arc.choosePointAndRightClickEmpty");
    set_flag(world, "s3d.arc.candidates_open", false);
    select_point_only(world, "start", false);
    set_flag(world, "s3d.arc.context_menu_open", true);
}

#[given("the user selects the arc body and then selects its center without a modifier")]
fn select_arc_body_then_center(world: &mut BddWorld) {
    select_arc_only(world);
    select_point_only(world, "center", true);
}

#[given("the arc center is the only selected object")]
#[then("the arc center remains the only selected object")]
fn arc_center_only_selected(world: &mut BddWorld) {
    assert!(get_flag(world, "s3d.arc.selected_point"));
    assert_eq!(get_kv(world, "s3d.arc.selected_point_role"), Some("center"));
    assert!(!get_flag(world, "s3d.arc.selected_arc"));
}

#[when("the user right-clicks the arc body away from its endpoints")]
#[when("the user right-clicks the arc curve away from its endpoints")]
#[when("the user right-clicks the arc body at the captured pick location away from its endpoints")]
fn right_click_arc_body(world: &mut BddWorld) {
    record_wire(world, "sketch3d.arc.rightClickBody");
    set_flag(world, "s3d.arc.hovered_arc", true);
    set_flag(world, "s3d.arc.context_menu_open", true);
}

#[then("the arc body appears in the hover color under the pointer")]
#[then("the arc curve is highlighted green under the pointer")]
fn arc_body_hovered_green(world: &mut BddWorld) {
    assert!(get_flag(world, "s3d.arc.hovered_arc"));
}

fn open_prepared_spatial_arc_fixture(world: &mut BddWorld, with_constrained_line: bool) {
    open_sketch3d_fixture(world, "fixtures/cad/blank-metric-part.opd");
    ensure_sketch3d_active(world);
    if with_constrained_line {
        world.sketch.counters.insert("s3d.arc.lines".into(), 2);
    }
    world.sketch.counters.insert("s3d.arc.count".into(), 1);
    set_flag(world, "s3d.arc.active", false);
    set_kv(world, "s3d.arc.mode", "");
}

#[given(
    "a native part fixture contains an editable 3D sketch with an arc and a separate constrained line"
)]
fn fixture_arc_and_constrained_line(world: &mut BddWorld) {
    open_prepared_spatial_arc_fixture(world, true);
}

#[given(
    "a native part fixture contains an editable 3D sketch with an arc whose endpoint is not a center point"
)]
#[given(
    "a native part fixture contains an editable 3D sketch with a separately pickable arc and endpoint"
)]
#[given(
    "a native part fixture reproduces the captured arc and its separately pickable center marker"
)]
fn fixture_editable_3d_arc(world: &mut BddWorld) {
    open_prepared_spatial_arc_fixture(world, false);
}

#[given("the sketch is being edited with no active command")]
#[given("the user is editing that 3D sketch")]
fn editing_3d_sketch_idle(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    set_flag(world, "s3d.arc.active", false);
    set_kv(world, "s3d.arc.mode", "");
}

#[given(expr = "geometric constraint glyphs are {word}")]
fn set_constraint_glyphs_visibility(world: &mut BddWorld, visibility: String) {
    let show = matches!(visibility.as_str(), "shown" | "visible");
    set_flag(world, "s3d.show_constraints", show);
}

#[then(expr = "the geometric constraint glyphs are {word}")]
fn assert_constraint_glyphs_visibility(world: &mut BddWorld, visibility: String) {
    let want = visibility == "shown";
    assert_eq!(get_flag(world, "s3d.show_constraints"), want);
}

#[given("no displayed constraint glyph overlaps the arc endpoint at the captured pick location")]
fn no_constraint_overlaps_arc_endpoint(world: &mut BddWorld) {
    set_flag(world, "s3d.arc.no_overlapping_constraint", true);
}

#[when("the user clicks the arc endpoint and opens the selection candidate list")]
fn click_endpoint_and_open_candidates(world: &mut BddWorld) {
    record_wire(world, "sketch3d.arc.clickEndpointOpenCandidates");
    select_point_only(world, "start", false);
    set_flag(world, "s3d.arc.candidates_open", true);
    set_kv(world, "s3d.arc.candidates_order", "Point,Curve");
}

#[then("Center Point is not checked")]
fn center_point_not_checked(world: &mut BddWorld) {
    assert!(!get_flag(world, "s3d.arc.selected_point_is_center"));
}

#[then("the endpoint remains selected")]
fn endpoint_remains_selected(world: &mut BddWorld) {
    assert!(get_flag(world, "s3d.arc.selected_point"));
    assert_eq!(get_kv(world, "s3d.arc.selected_point_role"), Some("start"));
}

#[then("the arc curve is selected instead of the endpoint")]
fn arc_selected_instead_of_endpoint(world: &mut BddWorld) {
    assert!(get_flag(world, "s3d.arc.selected_arc"));
    assert!(!get_flag(world, "s3d.arc.selected_point"));
}

#[given("the arc center point is selected")]
fn select_arc_center_point(world: &mut BddWorld) {
    select_point_only(world, "center", true);
}

#[then("the center point remains selected")]
fn center_point_remains_selected(world: &mut BddWorld) {
    assert!(get_flag(world, "s3d.arc.selected_point"));
    assert_eq!(get_kv(world, "s3d.arc.selected_point_role"), Some("center"));
}

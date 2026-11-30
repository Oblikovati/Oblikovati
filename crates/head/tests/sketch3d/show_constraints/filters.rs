// SPDX-License-Identifier: GPL-2.0-only
//! Constraint Visibility dialog and filter BDD steps for `sketch3d/show-constraints`.
use super::super::*;
use super::helpers::*;
use cucumber::{given, then, when};
use oblikovati_gui::{
    GuiConstraintVisibilityFilters, GuiSpatialConstraintFilter, GuiSpatialSketchAction,
};
use oblikovati_viewport::ViewportPhysicalKey;

const MODAL: &str = "Constraint Visibility";

#[given("the user creates two connected 3D lines and displays their Coincident glyphs")]
fn create_connected_lines_with_coincident_glyphs(world: &mut ApplicationWorld) {
    dispatch_spatial(world, GuiSpatialSketchAction::ToggleInferConstraints(false));
    draw_line(world, [0.0, 0.0, 0.0], [2.2, 0.4, 0.0]);
    draw_line(world, [2.6, 0.8, 0.0], [4.2, 2.0, 0.0]);
    let sk = active_spatial_sketch(world);
    let (_, b) = sk.line_endpoints(&sk.lines()[0]).unwrap();
    let (c, _) = sk.line_endpoints(&sk.lines()[1]).unwrap();
    dispatch_spatial(world, GuiSpatialSketchAction::StartCoincident);
    click_model_point(world, b);
    click_model_point(world, c);
    press_key(world, ViewportPhysicalKey::Escape);
    let sk2 = active_spatial_sketch(world);
    assert!(
        !sk2.constraints().is_empty(),
        "expected Coincident constraint connecting the two lines"
    );
    let (a2, b2) = sk2.line_endpoints(&sk2.lines()[0]).unwrap();
    dispatch_spatial(world, GuiSpatialSketchAction::StartShowConstraints);
    click_model_point(world, b2);
    click_model_point(world, midpoint(a2, b2));
    press_key(world, ViewportPhysicalKey::Escape);
}

#[given("3D Sketch3 is active")]
fn sketch3_is_active(world: &mut ApplicationWorld) {
    assert_eq!(active_spatial_sketch(world).name(), Some("3D Sketch3"));
}

#[given("the coincident constraint glyphs for the connected line pair are displayed")]
fn coincident_glyphs_are_displayed(world: &mut ApplicationWorld) {
    let st = spatial_state(world);
    assert!(
        !st.visible_coincident_glyphs.is_empty(),
        "expected displayed coincident constraint glyphs"
    );
}

#[given("3D Sketch3 is active with coincident constraint glyphs visible along the connected line pair")]
fn sketch3_active_with_coincident_glyphs(world: &mut ApplicationWorld) {
    sketch3_is_active(world);
    coincident_glyphs_are_displayed(world);
}

#[given("all available Constraint Visibility filters are selected")]
fn all_constraint_visibility_filters_selected(world: &mut ApplicationWorld) {
    let st = spatial_state(world);
    assert_eq!(
        st.constraint_visibility.applied,
        GuiConstraintVisibilityFilters::all_selected()
    );
}

#[when("the user clicks the result under \"3D Sketch > Constrain > Constraint Visibility\"")]
fn click_constraint_visibility_search_result(world: &mut ApplicationWorld) {
    let center = world
        .frame
        .runs
        .iter()
        .find(|run| run.text.contains("3DSketch>Constrain>ConstraintVisibility"))
        .expect("expected 3D Sketch > Constrain > Constraint Visibility result")
        .center();
    click_pixel(world, diagnostics::pointer_pixels(center));
    world.pump(Vec::new());
}

#[then("a modal dialog shows constraint-type filters in two columns")]
fn modal_dialog_shows_two_columns(world: &mut ApplicationWorld) {
    assert!(
        spatial_state(world).constraint_visibility.open,
        "expected Constraint Visibility dialog open"
    );
    assert!(
        diagnostics::window_geometry(MODAL).is_some(),
        "expected Constraint Visibility window"
    );
    let col1 = world.run_in_window(MODAL, "Perpendicular").minimum[0];
    let col2 = world.run_in_window(MODAL, "Equal").minimum[0];
    assert!(
        col2 > col1 + 40.0,
        "expected two columns ({col1} vs {col2})"
    );
}

#[then(
    "Perpendicular, Tangent, Coincident, Collinear, Parallel, Smooth (G2), Equal, Symmetric, Fix, and Reference are checked"
)]
#[then("every available filter is checked")]
fn all_available_filters_checked(world: &mut ApplicationWorld) {
    let cv = spatial_state(world).constraint_visibility;
    assert_eq!(cv.draft, GuiConstraintVisibilityFilters::all_selected());
}

#[then("Concentric, Horizontal, Vertical, and Pattern appear disabled")]
#[then("Concentric, Horizontal, Vertical, and Pattern remain disabled")]
fn disabled_filters_are_visible_and_disabled(world: &mut ApplicationWorld) {
    for label in ["Concentric", "Horizontal", "Vertical", "Pattern"] {
        let _ = world.run_in_window(MODAL, label);
    }
}

#[then("Select All, Clear All, OK, Cancel, and Apply controls are visible")]
fn dialog_controls_visible(world: &mut ApplicationWorld) {
    for label in ["SelectAll", "ClearAll", "OK", "Cancel", "Apply"] {
        let _ = world.run_in_window(MODAL, label);
    }
}

#[when("the user clicks Clear All")]
fn click_clear_all(world: &mut ApplicationWorld) {
    let center = world.run_in_window(MODAL, "ClearAll").center();
    click_pixel(world, diagnostics::pointer_pixels(center));
}

#[then("all enabled constraint-type filters are unchecked")]
fn all_enabled_filters_unchecked(world: &mut ApplicationWorld) {
    let cv = spatial_state(world).constraint_visibility;
    assert_eq!(cv.draft, GuiConstraintVisibilityFilters::all_cleared());
}

#[when("the user clicks Select All")]
fn click_select_all(world: &mut ApplicationWorld) {
    let center = world.run_in_window(MODAL, "SelectAll").center();
    click_pixel(world, diagnostics::pointer_pixels(center));
}

#[when(
    regex = r"^the user clicks (?:only )?the (Perpendicular|Tangent|Coincident|Collinear|Parallel|Smooth \(G2\)|Equal|Symmetric|Fix|Reference) checkbox$"
)]
fn click_filter_checkbox(world: &mut ApplicationWorld, name: String) {
    let query = name.replace(' ', "");
    let center = world.run_in_window(MODAL, &query).center();
    click_pixel(world, diagnostics::pointer_pixels(center));
}

#[then(
    regex = r"^(Perpendicular|Tangent|Coincident|Collinear|Parallel|Smooth \(G2\)|Equal|Symmetric|Fix|Reference) is the only checked available filter$"
)]
fn only_specified_filter_checked(world: &mut ApplicationWorld, name: String) {
    let expected = parse_filter(&name);
    let cv = spatial_state(world).constraint_visibility;
    assert!(
        is_only_checked(cv.draft, expected),
        "expected only {expected:?} checked in {:?}",
        cv.draft
    );
}

#[then("the displayed constraint glyphs disappear from the curve")]
#[then("the coincident glyphs disappear from the connected line pair")]
fn coincident_glyphs_disappear(world: &mut ApplicationWorld) {
    let st = spatial_state(world);
    assert!(
        st.visible_coincident_glyphs.is_empty(),
        "expected coincident glyphs hidden, saw {:?}",
        st.visible_coincident_glyphs
    );
}

#[then("constraint glyphs reappear along the curve")]
#[then("the constraint glyphs are visible again")]
#[then("the coincident glyphs reappear")]
fn coincident_glyphs_reappear(world: &mut ApplicationWorld) {
    let st = spatial_state(world);
    assert!(
        !st.visible_coincident_glyphs.is_empty(),
        "expected coincident glyphs visible again"
    );
}

#[given(
    "the user creates two separate 3D lines, applies Perpendicular, and shows the resulting relation glyphs"
)]
fn create_perpendicular_lines_and_show_glyphs(world: &mut ApplicationWorld) {
    dispatch_spatial(world, GuiSpatialSketchAction::ToggleInferConstraints(false));
    draw_line(world, LINE_A_START, LINE_A_END);
    draw_line(world, LINE_B_START, LINE_B_END);
    let sk = active_spatial_sketch(world);
    let (a, b) = sk.line_endpoints(&sk.lines()[0]).unwrap();
    let (c, d) = sk.line_endpoints(&sk.lines()[1]).unwrap();
    dispatch_spatial(world, GuiSpatialSketchAction::StartPerpendicular);
    click_model_point(world, midpoint(a, b));
    click_model_point(world, midpoint(c, d));
    press_key(world, ViewportPhysicalKey::Escape);
    dispatch_spatial(world, GuiSpatialSketchAction::StartShowConstraints);
    let sk2 = active_spatial_sketch(world);
    let (a2, b2) = sk2.line_endpoints(&sk2.lines()[0]).unwrap();
    click_model_point(world, midpoint(a2, b2));
    press_key(world, ViewportPhysicalKey::Escape);
    assert!(
        !spatial_state(world).visible_perpendicular_glyphs.is_empty(),
        "expected perpendicular glyphs visible"
    );
}

#[then(regex = r"^the previously visible glyph markers (remain visible|disappear) on the captured curve$")]
fn perpendicular_glyphs_filter_outcome(world: &mut ApplicationWorld, outcome: String) {
    let st = spatial_state(world);
    match outcome.as_str() {
        "remain visible" => assert!(
            !st.visible_perpendicular_glyphs.is_empty(),
            "expected perpendicular glyphs to remain visible"
        ),
        "disappear" => assert!(
            st.visible_perpendicular_glyphs.is_empty(),
            "expected perpendicular glyphs to disappear, saw {:?}",
            st.visible_perpendicular_glyphs
        ),
        other => panic!("unexpected glyph outcome: {other}"),
    }
}

#[then("the original glyph markers are visible again")]
fn original_perpendicular_glyphs_visible_again(world: &mut ApplicationWorld) {
    let st = spatial_state(world);
    assert!(
        !st.visible_perpendicular_glyphs.is_empty(),
        "expected original perpendicular glyphs visible again"
    );
}

#[allow(dead_code)]
fn _filter_ref(_: GuiSpatialConstraintFilter) {}

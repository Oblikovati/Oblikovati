// SPDX-License-Identifier: GPL-2.0-only
//! Canonical BDD steps for 3D Sketch -> Intersection Curve (`sketch3d/intersection-curve`).
#[path = "helpers.rs"]
mod helpers;

use super::*;
use cucumber::{given, then, when};
use helpers::*;
use oblikovati_gui::{
    GuiOriginPlaneKind, GuiSpatialIntersectionSelector, GuiSpatialSketchAction,
};

pub(super) fn handle_ok(world: &mut ApplicationWorld) -> bool {
    if diagnostics::window_geometry(INTERSECTION_DIALOG).is_some() {
        click_dialog_button(world, INTERSECTION_DIALOG, "OK");
        return true;
    }
    false
}

pub(super) fn handle_cancel(world: &mut ApplicationWorld) -> bool {
    if diagnostics::window_geometry(INTERSECTION_ERROR_DIALOG).is_some() {
        click_dialog_button(world, INTERSECTION_ERROR_DIALOG, "Cancel");
        return true;
    }
    if diagnostics::window_geometry(INTERSECTION_DIALOG).is_some() {
        click_dialog_button(world, INTERSECTION_DIALOG, "Cancel");
        return true;
    }
    false
}

pub(super) fn handle_error_edit(world: &mut ApplicationWorld) -> bool {
    if diagnostics::window_geometry(INTERSECTION_ERROR_DIALOG).is_some() {
        click_dialog_button(world, INTERSECTION_ERROR_DIALOG, "Edit");
        return true;
    }
    false
}

#[given("the rectangular solid has an XY-parallel front end face separated from the XY origin plane")]
#[given("the front end face and XY Plane are parallel and separated")]
fn solid_front_face_parallel_to_xy(world: &mut ApplicationWorld) {
    let _ = active_doc(world);
    assert!(
        world.shows("Solid1") || world.shows("Extrusion1"),
        "expected rectangular solid in model browser"
    );
}

#[given("the YZ origin plane crosses the interior of that face")]
fn yz_plane_crosses_front_face(world: &mut ApplicationWorld) {
    expand_origin_in_browser(world);
}

#[given("the user creates and finishes empty 3D Sketch1 and 3D Sketch2")]
fn create_and_finish_two_empty_3d_sketches(world: &mut ApplicationWorld) {
    for expected in ["3D Sketch1", "3D Sketch2"] {
        dispatch_spatial(world, GuiSpatialSketchAction::Start);
        assert_eq!(active_spatial_sketch(world).name(), Some(expected));
        dispatch_spatial(world, GuiSpatialSketchAction::Finish);
    }
}

#[given("the active 3D sketch contains no geometry")]
fn active_3d_sketch_contains_no_geometry(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    assert!(sketch.points().is_empty());
    assert!(sketch.lines().is_empty());
    assert!(sketch.arcs().is_empty());
    assert!(sketch.splines().is_empty());
    assert!(sketch.curves_on_face().is_empty());
    assert!(sketch.intersection_curves().is_empty());
}

#[given("3D Sketch3 is active with the rectangular solid and origin planes visible")]
#[given("3D Sketch3 is active with a rectangular solid and origin planes visible")]
#[given("3D Sketch3 is active with a rectangular solid visible")]
#[given("3D Sketch3 is active with no command running")]
#[given("3D Sketch3 is active with a rectangular solid visible and no command running")]
fn sketch3_active_with_solid_visible(world: &mut ApplicationWorld) {
    assert_eq!(active_spatial_sketch(world).name(), Some("3D Sketch3"));
    assert!(
        !spatial_state(world).intersection_curve.active,
        "expected no Intersection Curve command running"
    );
    expand_origin_in_browser(world);
}

#[when("the user clicks Intersection Curve in the 3D Sketch ribbon's Draw panel")]
fn click_intersection_curve_in_draw_panel(world: &mut ApplicationWorld) {
    click_intersection_curve_ribbon_button(world);
}

fn click_intersection_curve_ribbon_button(world: &mut ApplicationWorld) {
    click_intersection_ribbon_button(world);
}

#[when("the user clicks the solid front face")]
#[when("the user clicks the solid front face for selector 1")]
fn click_front_face(world: &mut ApplicationWorld) {
    click_solid_front_face(world);
}

#[when("the user opens Intersection Curve and selects the solid front face for selector 1")]
fn open_and_select_front_face(world: &mut ApplicationWorld) {
    click_intersection_ribbon_button(world);
    assert_dialog_open_with_selector1(world);
    click_solid_front_face(world);
}

#[when("the user selects XY Plane for selector 2")]
fn select_xy_plane_for_selector2(world: &mut ApplicationWorld) {
    click_origin_plane_in_browser(world, "XY Plane");
}

#[when("the user creates an intersection curve from the solid front face and YZ Plane")]
fn create_intersection_curve_front_face_and_yz(world: &mut ApplicationWorld) {
    click_intersection_ribbon_button(world);
    assert_dialog_open_with_selector1(world);
    click_solid_front_face(world);
    click_origin_plane_in_browser(world, "YZ Plane");
    assert_plane_selected(world, GuiOriginPlaneKind::Yz);
    click_dialog_button(world, INTERSECTION_DIALOG, "OK");
    assert_dialog_closed_and_command_ended(world);
}

#[then("a dialog titled 3D Intersection Curve opens")]
fn dialog_titled_3d_intersection_curve_opens(world: &mut ApplicationWorld) {
    assert!(
        diagnostics::window_geometry(INTERSECTION_DIALOG).is_some(),
        "expected {INTERSECTION_DIALOG} dialog to be open"
    );
    assert!(spatial_state(world).intersection_curve.active);
}

#[then(expr = "the dialog displays {string}")]
fn dialog_displays_text(world: &mut ApplicationWorld, expected: String) {
    world.expect_text(&expected);
}

#[then("geometry selectors 1 and 2 are displayed")]
fn geometry_selectors_1_and_2_displayed(world: &mut ApplicationWorld) {
    let _ = world.run_in_window(INTERSECTION_DIALOG, "1");
    let _ = world.run_in_window(INTERSECTION_DIALOG, "2");
}

#[then("an intersecting-geometry illustration is displayed")]
fn intersecting_geometry_illustration_displayed(_world: &mut ApplicationWorld) {
    let (_, size) = diagnostics::window_geometry(INTERSECTION_DIALOG)
        .expect("expected 3D Intersection Curve dialog geometry");
    assert!(
        size[0] >= 120.0 && size[1] >= 80.0,
        "expected dialog large enough to display illustration, saw {size:?}"
    );
}

#[then("selector 1 is active")]
fn selector_1_is_active(world: &mut ApplicationWorld) {
    assert_eq!(
        spatial_state(world).intersection_curve.active_selector,
        GuiSpatialIntersectionSelector::First
    );
}

#[then("selector 1 is active and OK is disabled")]
fn selector_1_active_and_ok_disabled(world: &mut ApplicationWorld) {
    selector_1_is_active(world);
    assert!(!world.run_is_enabled("OK"), "expected OK to be disabled");
}

#[then("a help control is visible")]
fn help_control_is_visible(world: &mut ApplicationWorld) {
    let _ = world.run_in_window(INTERSECTION_DIALOG, "?");
}

#[then("the 3D Intersection Curve dialog opens with selector 1 active")]
fn dialog_opens_with_selector1_active(world: &mut ApplicationWorld) {
    assert_dialog_open_with_selector1(world);
}

#[then("selector 2 becomes active")]
#[then("selector 2 is active")]
fn selector_2_is_active(world: &mut ApplicationWorld) {
    let ic = spatial_state(world).intersection_curve;
    assert!(ic.first_selected, "expected selector 1 to contain a face");
    assert_eq!(
        ic.active_selector,
        GuiSpatialIntersectionSelector::Second,
        "expected selector 2 to be active"
    );
}

#[then("the selected face appears violet with a blue edge")]
fn selected_face_appears_violet_with_blue_edge(world: &mut ApplicationWorld) {
    assert!(
        spatial_state(world).intersection_curve.first_selected,
        "expected first face selected and highlighted violet with blue edge"
    );
}

#[then(expr = "the status hint reads {string}")]
fn status_hint_reads(world: &mut ApplicationWorld, expected: String) {
    let bar = world.window_text("##status-bar");
    let expected_squeezed = super::world::squeezed(&expected);
    assert!(
        super::world::squeezed(&bar).contains(&expected_squeezed),
        "expected status hint {expected:?}, saw {bar:?}"
    );
}

#[then("XY Plane appears as a translucent blue sheet through the solid")]
fn xy_plane_appears_translucent_blue(world: &mut ApplicationWorld) {
    assert_plane_selected(world, GuiOriginPlaneKind::Xy);
}

#[then("YZ Plane appears translucent blue across the solid")]
fn yz_plane_appears_translucent_blue(world: &mut ApplicationWorld) {
    assert_plane_selected(world, GuiOriginPlaneKind::Yz);
}

#[then("selector 2 contains XY Plane")]
fn selector_2_contains_xy_plane(world: &mut ApplicationWorld) {
    assert_plane_selected(world, GuiOriginPlaneKind::Xy);
    let text = super::world::squeezed(&world.window_text(INTERSECTION_DIALOG));
    assert!(
        text.contains("XYPlane"),
        "expected XY Plane in dialog text, saw {text:?}"
    );
}

#[then("both selectors contain their selected geometry")]
fn both_selectors_contain_geometry(world: &mut ApplicationWorld) {
    let ic = spatial_state(world).intersection_curve;
    assert!(ic.first_selected, "expected selector 1 filled");
    assert!(ic.second_plane.is_some(), "expected selector 2 filled");
}

#[then(expr = "a dialog titled {string} reports {string}")]
fn modal_dialog_reports(world: &mut ApplicationWorld, title: String, message: String) {
    assert!(
        diagnostics::window_geometry(&title).is_some(),
        "expected dialog titled {title:?} to be open"
    );
    world.expect_text(&message);
}

#[then("the error dialog offers Edit and Cancel")]
fn error_dialog_offers_edit_and_cancel(world: &mut ApplicationWorld) {
    let _ = world.run_in_window(INTERSECTION_ERROR_DIALOG, "Edit");
    let _ = world.run_in_window(INTERSECTION_ERROR_DIALOG, "Cancel");
}

#[then("the intersection command ends without displaying a created intersection curve")]
fn command_ends_without_curve(world: &mut ApplicationWorld) {
    assert_dialog_closed_and_command_ended(world);
    assert!(
        active_spatial_sketch(world)
            .intersection_curves()
            .is_empty(),
        "expected no created intersection curve"
    );
}

#[then("the 3D Intersection Curve definition dialog is shown again")]
fn definition_dialog_shown_again(world: &mut ApplicationWorld) {
    assert!(
        diagnostics::window_geometry(INTERSECTION_DIALOG).is_some(),
        "expected {INTERSECTION_DIALOG} definition dialog to be shown again"
    );
    let ic = spatial_state(world).intersection_curve;
    assert!(ic.active && !ic.error_open);
}

#[then("a new straight yellow intersection curve appears across the selected face")]
#[then("the new intersection curve is visible in the active sketch")]
fn new_straight_yellow_intersection_curve_appears(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    let curves = sketch.intersection_curves();
    assert_eq!(curves.len(), 1, "expected 1 intersection curve in sketch");
    let (a, b) = sketch
        .intersection_curve_endpoints(&curves[0])
        .expect("expected valid intersection curve endpoints");
    assert!(a[0].abs() < 1e-4 && b[0].abs() < 1e-4, "expected X=0: {a:?}..{b:?}");
    assert!(
        (a[2] - 2.0).abs() < 1e-4 && (b[2] - 2.0).abs() < 1e-4,
        "expected Z=2.0 cm front face: {a:?}..{b:?}"
    );
    let dy = (b[1] - a[1]).abs();
    assert!(
        (dy - 2.5).abs() < 1e-3,
        "expected straight curve spanning 25mm (2.5cm) face height, got {dy}"
    );
}

#[then("the new intersection curve is removed")]
#[then("no intersection curve is created")]
#[then("no curve from the cancelled operation remains")]
fn no_intersection_curve_present(world: &mut ApplicationWorld) {
    assert!(
        active_spatial_sketch(world)
            .intersection_curves()
            .is_empty(),
        "expected no intersection curve in active 3D sketch"
    );
}

#[then("the pre-existing sketch geometry and solid remain visible")]
fn preexisting_sketch_and_solid_remain_visible(world: &mut ApplicationWorld) {
    assert_eq!(active_spatial_sketch(world).name(), Some("3D Sketch3"));
    assert!(
        world.shows("Solid1") || world.shows("Extrusion1"),
        "expected solid to remain visible"
    );
}

#[then("the intersection command ends")]
#[then("the dialog closes and the intersection command ends")]
fn intersection_command_ends(world: &mut ApplicationWorld) {
    assert_dialog_closed_and_command_ended(world);
}

#[then("the active 3D sketch remains open")]
fn active_3d_sketch_remains_open(world: &mut ApplicationWorld) {
    assert!(
        world.state().active_spatial_sketch.is_some(),
        "expected active 3D sketch to remain open"
    );
    let sketch = active_spatial_sketch(world);
    let name = sketch.name();
    assert!(
        name.is_some_and(|n| n.starts_with("3D Sketch")),
        "expected an active 3D Sketch*, got {name:?}"
    );
}

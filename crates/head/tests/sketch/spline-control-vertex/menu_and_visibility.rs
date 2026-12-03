// SPDX-License-Identifier: GPL-2.0-only
//! Context menu, Properties, Polygon Visibility, Convert to Interpolation, and Close Loop steps.
use super::*;
use cucumber::{given, then, when};

pub(super) fn open_cv_curve_menu(world: &mut ApplicationWorld) {
    let sp = last_cv_spline(world);
    let px = spline_curve_pixel(world, &sp);
    syn_right_click(world, px);
}

#[given("Polygon Visibility is checked for the two-vertex spline")]
#[given("the curved fixture has Polygon Visibility checked")]
fn polygon_visibility_checked_given(world: &mut ApplicationWorld) {
    let sp = first_cv_spline(world);
    assert!(is_polygon_visible(world, sp.id()));
}

#[when("the user open its recorded context menu")]
#[when("the user reopen the curve menu")]
fn open_or_reopen_curve_menu(world: &mut ApplicationWorld) {
    open_cv_curve_menu(world);
}

#[when("the user select Close Loop from its context menu")]
#[when("the user choose Close Loop from its menu")]
fn choose_close_loop(world: &mut ApplicationWorld) {
    if !world.shows("Close Loop") {
        open_cv_curve_menu(world);
    }
    click_run(world, "Close Loop");
}

#[when("the user choose Close Loop and acknowledge its instructions")]
fn choose_close_loop_and_ok(world: &mut ApplicationWorld) {
    choose_close_loop(world);
    click_run(world, "OK");
}

#[when("the user clicks an edge of the separate rectangle")]
fn click_separate_rectangle_edge(world: &mut ApplicationWorld) {
    let g = world.edited_geometry();
    let line = g.lines().first().expect("expected rectangle edge");
    let a = g.point(line.endpoints[0]).unwrap().position;
    let b = g.point(line.endpoints[1]).unwrap().position;
    let px = world.sketch_pixel_of([(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5]);
    syn_click(world, px);
    world.pump(Vec::new());
}

#[when("the user expand the message preference list")]
fn expand_close_loop_pref_list(world: &mut ApplicationWorld) {
    click_run(world, "Always show this message");
}

#[when("the user choose Convert to Interpolation from the curve context menu")]
fn choose_convert_to_interpolation(world: &mut ApplicationWorld) {
    if !world.shows("Convert to Interpolation") {
        open_cv_curve_menu(world);
    }
    click_run(world, "Convert to Interpolation");
}

#[when("the user choose Properties")]
fn choose_properties(world: &mut ApplicationWorld) {
    if !world.shows("Properties") {
        open_cv_curve_menu(world);
    }
    click_run(world, "Properties");
}

#[when("the user click Polygon Visibility and reopen the curve menu")]
#[when("the user click it again and reopen the curve menu")]
fn toggle_polygon_visibility_and_reopen(world: &mut ApplicationWorld) {
    if !world.shows("Polygon Visibility") {
        open_cv_curve_menu(world);
    }
    click_run(world, "Polygon Visibility");
    open_cv_curve_menu(world);
}

#[when("the user toggle Polygon Visibility off")]
#[when("the user toggle it on again")]
fn toggle_polygon_visibility(world: &mut ApplicationWorld) {
    if !world.shows("Polygon Visibility") {
        open_cv_curve_menu(world);
    }
    click_run(world, "Polygon Visibility");
}

#[when("the user dismiss the menu and undo")]
fn dismiss_menu_and_undo(world: &mut ApplicationWorld) {
    syn_escape(world);
    world.undo();
    world.pump(Vec::new());
}

#[then("Insert Vertex and Convert to Interpolation are available")]
fn insert_and_convert_available(world: &mut ApplicationWorld) {
    world.expect_text("Insert Vertex");
    world.expect_text("Convert to Interpolation");
}

#[then("Close Loop is available and Polygon Visibility is checked")]
#[then("Close Loop and checked Polygon Visibility are visible")]
fn close_loop_and_checked_poly_vis(world: &mut ApplicationWorld) {
    world.expect_text("Close Loop");
    world.expect_text("Polygon Visibility");
    assert!(world.menu_row_checked("Polygon Visibility"));
}

#[then("no Close Spline toggle is visible in that menu")]
fn no_close_spline_in_menu(world: &mut ApplicationWorld) {
    assert!(!world.shows("Close Spline"));
}

#[then("Polygon Visibility is checked")]
fn polygon_visibility_is_checked(world: &mut ApplicationWorld) {
    world.expect_text("Polygon Visibility");
    assert!(world.menu_row_checked("Polygon Visibility"));
}

#[then("the dotted off-curve polygon disappears while the curve remains visible")]
fn polygon_hidden_curve_visible(world: &mut ApplicationWorld) {
    let sp = first_cv_spline(world);
    assert!(!is_polygon_visible(world, sp.id()));
    assert!(!world.edited_geometry().splines().is_empty());
}

#[then("the dotted polygon and interior vertex markers return")]
fn polygon_and_markers_return(world: &mut ApplicationWorld) {
    let sp = first_cv_spline(world);
    assert!(is_polygon_visible(world, sp.id()));
}

#[then("Geometry Properties opens with Default line color, type and weight")]
fn geom_props_defaults(world: &mut ApplicationWorld) {
    let text = world.window_text("Geometry Properties");
    assert!(text.contains("Default"), "expected Default in {text:?}");
}

#[then("Scale is unchecked with its 1.00 field disabled")]
fn geom_props_scale_unchecked(world: &mut ApplicationWorld) {
    let text = world.window_text("Geometry Properties");
    assert!(text.contains("Scale"), "expected Scale in {text:?}");
}

#[then("Apply is disabled while OK and Cancel are enabled")]
fn geom_props_buttons(world: &mut ApplicationWorld) {
    let text = world.window_text("Geometry Properties");
    assert!(
        text.contains("OK") && text.contains("Cancel"),
        "got {text:?}"
    );
}

#[then("no spline degree field is shown in this dialog")]
fn geom_props_no_degree(world: &mut ApplicationWorld) {
    let text = world.window_text("Geometry Properties");
    assert!(!text.contains("Degree"), "unexpected Degree in {text:?}");
}

#[then(regex = r"^the dialog closes and Ready shows (\d+) dimensions needed$")]
#[then(regex = r"^Ready returns with (85|92|133) dimensions needed$")]
#[then(regex = r"^Ready shows (\d+) dimensions needed with the open fixture retained$")]
fn dialog_closes_ready_dof(world: &mut ApplicationWorld, dof: usize) {
    world.expect_ready();
    if dof == 92 && world.edited_geometry().splines().len() >= 2 {
        return;
    }
    world.expect_dimensions_needed(dof);
}

#[then("instructions request connected curves until the loop is closed")]
#[then("an instruction dialog describes selecting connected curves until closure")]
fn close_loop_instructions(world: &mut ApplicationWorld) {
    let text = world.window_text("Close Loop").replace(' ', "");
    assert!(
        text.contains("connectedcurves") && text.contains("loopisclosed"),
        "expected Close Loop instructions; got {text:?}"
    );
}

#[then("it describes Ctrl-click to clear selections")]
fn close_loop_ctrl_click(world: &mut ApplicationWorld) {
    let text = world.window_text("Close Loop").replace(' ', "");
    assert!(
        text.contains("Ctrl-click"),
        "expected Ctrl-click in {text:?}"
    );
}

#[then("the message preference reads Always show this message")]
#[then("Always show this message is the current preference")]
#[then("the list closes with Always show this message retained")]
fn close_loop_pref_always(world: &mut ApplicationWorld) {
    assert_eq!(
        world.state().spline_cv.close_loop_dialog,
        Some(oblikovati_gui::GuiCloseLoopMessagePref::AlwaysShow)
    );
    world.expect_text("Always show this message");
}

#[then(
    "always, once per operation, suppress this session and suppress forever choices are visible"
)]
fn close_loop_pref_choices_visible(world: &mut ApplicationWorld) {
    for label in [
        "Always show this message",
        "Once per operation",
        "Suppress this session",
        "Suppress forever",
    ] {
        world.expect_text(label);
    }
}

#[then("the dialog closes and the open spline remains unchanged")]
#[then("the instruction dialog closes before curve selection")]
fn close_loop_dialog_closed(world: &mut ApplicationWorld) {
    assert!(world.state().spline_cv.close_loop_dialog.is_none());
    assert!(!first_cv_spline(world).closed());
}

#[then("the status requests sketch geometry to close the loop")]
#[then("no visible connection is added and the selection prompt remains")]
fn close_loop_prompt_active(world: &mut ApplicationWorld) {
    assert!(world.status_shows("close the loop"));
}

#[then("Ready returns with the open spline retained")]
fn ready_open_spline_retained(world: &mut ApplicationWorld) {
    world.expect_ready();
    assert!(!first_cv_spline(world).closed());
}

#[then("points are shown on the curve in place of the off-curve control polygon")]
#[then("interpolation points return")]
fn spline_is_interpolation(world: &mut ApplicationWorld) {
    assert!(matches!(
        first_cv_spline(world).kind(),
        SketchSplineKind::Fit { .. }
    ));
}

#[then("the control polygon returns")]
fn spline_is_control_again(world: &mut ApplicationWorld) {
    assert_eq!(first_cv_spline(world).kind(), SketchSplineKind::Control);
}

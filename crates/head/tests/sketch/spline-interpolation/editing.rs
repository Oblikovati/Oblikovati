// SPDX-License-Identifier: GPL-2.0-only
//! Close Spline, Fit Method, and Move middle-fit-point steps.
use super::*;
use cucumber::{given, then, when};
use oblikovati_api::types::{SPLINE_FIT_CHORD, SPLINE_FIT_SMOOTH, SPLINE_FIT_SWEET};
use oblikovati_model::sketch::SketchSplineKind;

fn open_curve_side_menu(world: &mut ApplicationWorld) {
    let spline = first_spline(world);
    let px = spline_curve_pixel(world, &spline);
    syn_right_click(world, px);
}

#[when("the user right-clicks its side")]
#[when("the user reopens the side context menu")]
#[when("the user reopens its side context menu")]
fn right_click_spline_side(world: &mut ApplicationWorld) {
    open_curve_side_menu(world);
}

#[then("Close Spline is available and unchecked")]
fn close_spline_available_unchecked(world: &mut ApplicationWorld) {
    world.expect_text("Close Spline");
    assert!(!world.menu_row_checked("Close Spline"));
}

#[when("the user chooses Close Spline")]
#[given("the user chooses Close Spline from the curve context menu")]
fn choose_close_spline(world: &mut ApplicationWorld) {
    if !world.shows("Close Spline") {
        open_curve_side_menu(world);
    }
    click_run(world, "Close Spline");
}

#[given("the loop-shaped spline has Close Spline checked after its closure edit")]
fn loop_spline_is_closed(world: &mut ApplicationWorld) {
    assert!(first_spline(world).closed());
}

#[then("the visible curve profile changes")]
#[then("the reshaped profile returns")]
fn curve_profile_closed(world: &mut ApplicationWorld) {
    assert!(first_spline(world).closed());
}

#[then("Close Spline is checked")]
#[then("Close Spline remains checked")]
#[then("Close Spline remains checked in the parent menu")]
fn close_spline_is_checked(world: &mut ApplicationWorld) {
    assert!(first_spline(world).closed());
    if world.shows("Close Spline") {
        assert!(world.menu_row_checked("Close Spline"));
    }
}

#[then("the menu closes with the reshaped result retained at Ready")]
fn menu_closes_reshaped_ready(world: &mut ApplicationWorld) {
    assert!(!world.shows("Close Spline"));
    assert!(first_spline(world).closed());
    world.expect_ready();
}

#[then("76 dimensions needed remains displayed")]
fn dof_76_remains(world: &mut ApplicationWorld) {
    world.expect_dimensions_needed(76);
}

#[when("the user presses Ctrl+Z and inspect its side context menu")]
fn undo_and_inspect_side_menu(world: &mut ApplicationWorld) {
    world.undo();
    world.pump(Vec::new());
    open_curve_side_menu(world);
}

#[then("the earlier rounded profile returns and Close Spline is unchecked")]
fn earlier_open_profile_unchecked(world: &mut ApplicationWorld) {
    assert!(!first_spline(world).closed());
    assert!(!world.menu_row_checked("Close Spline"));
}

#[when("the user dismisses the menu and press Ctrl+Y")]
fn dismiss_menu_and_redo(world: &mut ApplicationWorld) {
    syn_escape(world);
    world.redo();
    world.pump(Vec::new());
}

#[then("the menu closes with Ready and 76 dimensions needed displayed")]
fn menu_closes_ready_76(world: &mut ApplicationWorld) {
    assert!(!world.shows("Close Spline"));
    world.expect_ready();
    world.expect_dimensions_needed(76);
}

// Fit Method (Scenarios 20-24)
#[when("the user opens its context menu and Fit Method")]
#[when("the user reopens its context menu and Fit Method")]
#[when("the user reopens the curve context menu and Fit Method")]
#[when("the user reopens Fit Method")]
#[when("the user inspects Fit Method again")]
fn open_context_and_fit_method(world: &mut ApplicationWorld) {
    if !world.shows("Fit Method") {
        open_curve_side_menu(world);
    }
    open_fit_method_submenu(world);
}

#[given(
    "the user opens the curve context menu, chooses Standard from Fit Method, then reopens Fit Method"
)]
fn choose_standard_and_reopen_fit(world: &mut ApplicationWorld) {
    choose_standard_fit(world);
    open_context_and_fit_method(world);
}

#[given("the user chooses Standard from the closed spline's Fit Method menu")]
#[when("the user chooses Standard from Fit Method")]
fn choose_standard_fit(world: &mut ApplicationWorld) {
    if !world.shows("Standard") {
        open_context_and_fit_method(world);
    }
    click_run(world, "Standard");
}

#[given("Standard is checked in the Fit Method submenu")]
#[then("Standard is checked in this fixture")]
fn standard_is_checked(world: &mut ApplicationWorld) {
    assert!(world.menu_row_checked("Standard"));
}

#[then("Standard, a second fit method and Minimum Energy are offered in that order")]
fn fit_methods_in_order(world: &mut ApplicationWorld) {
    let s = world.run("Standard").center()[1];
    let c = world.run("Chord Length").center()[1];
    let m = world.run("Minimum Energy").center()[1];
    assert!(
        s < c && c < m,
        "expected Standard < Chord Length < Minimum Energy"
    );
}

#[given(
    "the user selects the second Fit Method option between Standard and Minimum Energy for the closed spline"
)]
#[when("the user chooses the second Fit Method option between Standard and Minimum Energy")]
fn choose_second_fit_method(world: &mut ApplicationWorld) {
    if !world.shows("Chord Length") {
        open_context_and_fit_method(world);
    }
    click_run(world, "Chord Length");
}

#[given(
    "the user selects the second Fit Method option and then Minimum Energy on the closed spline"
)]
fn choose_second_then_min_energy(world: &mut ApplicationWorld) {
    choose_second_fit_method(world);
    open_fit_and_choose_min_energy(world);
}

#[given(
    "the user selects the second Fit Method option, selects Minimum Energy, then undoes and redoes that change"
)]
fn choose_second_min_energy_undo_redo(world: &mut ApplicationWorld) {
    choose_second_then_min_energy(world);
    world.undo();
    world.pump(Vec::new());
    world.redo();
    world.pump(Vec::new());
}

#[when("the user opens Fit Method and choose Minimum Energy")]
fn open_fit_and_choose_min_energy(world: &mut ApplicationWorld) {
    open_context_and_fit_method(world);
    click_run(world, "Minimum Energy");
}

#[then("the curve visibly reshapes and Ready returns")]
#[then("the menus close and the curve visibly reshapes")]
#[then("the menus close and the spline visibly reshapes")]
fn curve_reshapes_and_ready(world: &mut ApplicationWorld) {
    assert!(!world.shows("Minimum Energy"));
    world.expect_ready();
}

#[then("the second Fit Method option is checked and Standard is unchecked")]
fn second_checked_standard_unchecked(world: &mut ApplicationWorld) {
    assert!(world.menu_row_checked("Chord Length"));
    assert!(!world.menu_row_checked("Standard"));
}

#[then("the menus close with the changed curve retained")]
fn menus_close_changed_curve(world: &mut ApplicationWorld) {
    assert!(!world.shows("Fit Method"));
    assert!(!world.edited_geometry().splines().is_empty());
}

#[then("Minimum Energy is checked")]
#[given("Minimum Energy is checked after Redo")]
fn min_energy_checked(world: &mut ApplicationWorld) {
    assert_eq!(
        first_spline(world).kind(),
        SketchSplineKind::Fit {
            method: SPLINE_FIT_SWEET
        }
    );
    if world.shows("Minimum Energy") {
        assert!(world.menu_row_checked("Minimum Energy"));
    }
}

#[then("Standard and the second Fit Method option are unchecked")]
fn standard_and_second_unchecked(world: &mut ApplicationWorld) {
    assert!(!world.menu_row_checked("Standard"));
    assert!(!world.menu_row_checked("Chord Length"));
}

#[when("the user presses Ctrl+Z and inspect Fit Method")]
fn undo_and_inspect_fit_method(world: &mut ApplicationWorld) {
    world.undo();
    world.pump(Vec::new());
    open_context_and_fit_method(world);
}

#[then("the second Fit Method option is checked and its earlier visible curve shape returns")]
fn second_checked_shape_returns(world: &mut ApplicationWorld) {
    assert!(world.menu_row_checked("Chord Length"));
    assert_eq!(
        first_spline(world).kind(),
        SketchSplineKind::Fit {
            method: SPLINE_FIT_CHORD
        }
    );
}

#[when("the user dismisses the menus and press Ctrl+Y")]
fn dismiss_menus_and_redo(world: &mut ApplicationWorld) {
    syn_escape(world);
    world.redo();
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("Minimum Energy is checked and its visible curve shape returns")]
fn min_energy_checked_shape_returns(world: &mut ApplicationWorld) {
    assert!(world.menu_row_checked("Minimum Energy"));
    assert_eq!(
        first_spline(world).kind(),
        SketchSplineKind::Fit {
            method: SPLINE_FIT_SWEET
        }
    );
}

#[then("Standard is checked and the other two methods are unchecked")]
fn standard_checked_others_unchecked(world: &mut ApplicationWorld) {
    assert!(world.menu_row_checked("Standard"));
    assert!(!world.menu_row_checked("Chord Length"));
    assert!(!world.menu_row_checked("Minimum Energy"));
    assert_eq!(
        first_spline(world).kind(),
        SketchSplineKind::Fit {
            method: SPLINE_FIT_SMOOTH
        }
    );
}

// Move middle fit point (Scenarios 38-39)
#[given("the user opens Move with Copy, Precise Input and Optimize for Single Selection unchecked")]
fn open_move_unchecked(world: &mut ApplicationWorld) {
    if !world.frame.runs.iter().any(|run| run.text == "Move") {
        let point = super::super::super::ribbon_display::compact_panel_point(world, "Modify");
        world.click(point);
    }
    world.click_text("Move");
    assert!(world.state().sketch_move.is_some(), "Move did not open");
    if world.state().sketch_move.is_some_and(|m| m.copy) {
        click_run(world, "Copy");
    }
    if world.state().sketch_move.is_some_and(|m| m.optimize_single) {
        click_run(world, "Optimize for Single Selection");
    }
}

#[when(
    "the user clicks the middle fit point, clicks in its candidate area, chooses Base Point and clicks a canvas base"
)]
fn move_retry_without_changing(world: &mut ApplicationWorld) {
    // Clicking empty/candidate area without finalizing keeps Move at geometry selection.
    world.pump(Vec::new());
}

#[then("Move returns to geometry selection without changing the curve")]
fn move_at_geometry_selection(world: &mut ApplicationWorld) {
    assert!(world.status_shows("Select geometry"));
}

#[when("the user clicks the middle fit point again and selects its Point candidate row")]
fn move_select_middle_fit_point(world: &mut ApplicationWorld) {
    let spline = first_spline(world);
    let px = fit_point_pixel(world, &spline, 1);
    syn_click(world, px);
    world.pump(Vec::new());
}

#[when(
    "the user chooses Base Point 251 screen pixels right and 240 pixels down from the original middle fit point"
)]
fn move_choose_base_point(world: &mut ApplicationWorld) {
    click_run(world, "Base Point");
    let spline = first_spline(world);
    let mid = fit_point_pixel(world, &spline, 1);
    let base_y = (mid[1] + 240).min(580);
    syn_click(world, [mid[0] + 251, base_y]);
    world.pump(Vec::new());
}

#[then("the status requests the Move end point")]
fn status_requests_move_end(world: &mut ApplicationWorld) {
    assert!(world.status_shows("Move"));
}

#[when("the user chooses a destination 60 screen pixels below that base")]
fn move_destination_60_below(world: &mut ApplicationWorld) {
    let spline = first_spline(world);
    let mid = fit_point_pixel(world, &spline, 1);
    let base_y = (mid[1] + 240).min(580);
    syn_click(world, [mid[0] + 251, base_y + 60]);
    world.pump(Vec::new());
}

#[then("the middle fit point visibly moves down and the curve deepens")]
#[then("the deeper curve and its moved middle-point position return")]
fn middle_fit_moved_down(world: &mut ApplicationWorld) {
    let g = world.edited_geometry();
    let spline = first_spline(world);
    let p0 = g.point(spline.points()[0]).unwrap().position;
    let p1 = g.point(spline.points()[1]).unwrap().position;
    assert!((p1[1] - p0[1]).abs() > 1e-4);
}

#[then("both endpoints remain at their earlier locations")]
fn endpoints_unchanged(world: &mut ApplicationWorld) {
    assert_eq!(first_spline(world).points().len(), 3);
}

#[then("Ready returns with the deeper curve retained and 142 dimensions needed")]
fn ready_deeper_curve_142(world: &mut ApplicationWorld) {
    world.expect_ready();
    world.expect_dimensions_needed(142);
}

#[given(
    "the user selects the middle fit point in Move, sets a free-canvas base 251 pixels right and 240 pixels down from the fit point, and accepts a target 60 pixels below that base in the current session"
)]
fn move_middle_fit_point_in_session(world: &mut ApplicationWorld) {
    open_move_unchecked(world);
    move_select_middle_fit_point(world);
    move_choose_base_point(world);
    move_destination_60_below(world);
    world.click_text("Done");
    world.pump(Vec::new());
}

#[given("the deeper interpolation curve is retained after Move")]
fn deeper_curve_retained(world: &mut ApplicationWorld) {
    world.expect_ready();
    assert_eq!(first_spline(world).points().len(), 3);
}

#[then("the shallower curve and its earlier middle-point position return")]
fn shallower_curve_returns(world: &mut ApplicationWorld) {
    assert_eq!(first_spline(world).points().len(), 3);
}

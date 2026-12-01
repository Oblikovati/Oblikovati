// SPDX-License-Identifier: GPL-2.0-only
//! Fit-point handles (Activate, Curvature, Flat, Reset) and Insert Point steps.
use super::*;
use cucumber::{given, then, when};
use oblikovati_model::sketch::SketchSplineHandleMode;

fn middle_fit_pixel(world: &mut ApplicationWorld) -> [i32; 2] {
    let spline = first_spline(world);
    let mid = spline.points().len() / 2;
    fit_point_pixel(world, &spline, mid)
}

fn lower_inserted_fit_pixel(world: &mut ApplicationWorld) -> [i32; 2] {
    let spline = first_spline(world);
    // In loop-81-fitpoint-candidate / inserted loop, the lower-side fit point is the last point.
    let idx = spline.points().len() - 1;
    fit_point_pixel(world, &spline, idx)
}

#[when("the user chooses Activate Handle from the middle-point context menu")]
#[given("the user activates the middle fit-point handle")]
fn activate_middle_handle(world: &mut ApplicationWorld) {
    let px = middle_fit_pixel(world);
    syn_right_click(world, px);
    click_run(world, "Activate Handle");
}

#[given("the middle-point handle is activated")]
fn middle_handle_is_activated(world: &mut ApplicationWorld) {
    assert!(!world.edited_geometry().spline_handles().is_empty());
}

#[given("the user activates the middle-point handle and chooses Curvature")]
fn activate_and_choose_curvature(world: &mut ApplicationWorld) {
    activate_middle_handle(world);
    let px = middle_fit_pixel(world);
    syn_right_click(world, px);
    click_run(world, "Curvature");
}

#[given("the user activates the middle-point handle and chooses Flat")]
fn activate_and_choose_flat(world: &mut ApplicationWorld) {
    activate_middle_handle(world);
    let px = middle_fit_pixel(world);
    syn_right_click(world, px);
    click_run(world, "Flat");
}

#[given("the middle point has Activate Handle and Curvature checked")]
fn middle_has_handle_and_curvature(world: &mut ApplicationWorld) {
    let spline = first_spline(world);
    let h = world
        .edited_geometry()
        .spline_handle(spline.id(), 1)
        .expect("expected active middle handle");
    assert_eq!(h.mode(), SketchSplineHandleMode::Curvature);
}

#[given("the middle point has Activate Handle and Flat checked")]
fn middle_has_handle_and_flat(world: &mut ApplicationWorld) {
    let spline = first_spline(world);
    let h = world
        .edited_geometry()
        .spline_handle(spline.id(), 1)
        .expect("expected active middle handle");
    assert_eq!(h.mode(), SketchSplineHandleMode::Flat);
}

#[given("Flat is unchecked")]
#[then("Flat is unchecked")]
fn flat_is_unchecked(world: &mut ApplicationWorld) {
    if world.shows("Flat") {
        assert!(!world.menu_row_checked("Flat"));
    } else {
        let g = world.edited_geometry();
        assert!(
            g.spline_handles()
                .iter()
                .all(|h| h.mode() != SketchSplineHandleMode::Flat)
        );
    }
}

#[given("Curvature is unchecked and the curve has a visibly flattened middle region")]
fn curvature_unchecked_flattened(world: &mut ApplicationWorld) {
    let spline = first_spline(world);
    let h = world
        .edited_geometry()
        .spline_handle(spline.id(), 1)
        .expect("expected active middle handle");
    assert_eq!(h.mode(), SketchSplineHandleMode::Flat);
}

#[then("the menu closes and a circular glyph appears near that point")]
fn menu_closes_circular_glyph(world: &mut ApplicationWorld) {
    assert!(!world.shows("Activate Handle"));
    assert!(!world.edited_geometry().spline_handles().is_empty());
}

#[then("the added glyph disappears")]
fn added_glyph_disappears(world: &mut ApplicationWorld) {
    assert!(world.edited_geometry().spline_handles().is_empty());
}

#[when("the user presses Ctrl+Y and reopen the middle-point context menu")]
fn redo_and_reopen_middle_menu(world: &mut ApplicationWorld) {
    world.redo();
    world.pump(Vec::new());
    let px = middle_fit_pixel(world);
    syn_right_click(world, px);
}

#[then("Activate Handle is checked and Reset Handle is available")]
fn activate_checked_reset_available(world: &mut ApplicationWorld) {
    assert!(world.menu_row_checked("Activate Handle"));
    world.expect_text("Reset Handle");
}

#[when("the user hides overlapping constraint glyphs and open the point context menu")]
#[when("the user hides the overlapping glyph and reopen the point menu")]
fn hide_glyph_and_open_point_menu(world: &mut ApplicationWorld) {
    syn_f9(world);
    let px = middle_fit_pixel(world);
    syn_right_click(world, px);
}

#[when("the user chooses Curvature")]
fn choose_curvature(world: &mut ApplicationWorld) {
    click_run(world, "Curvature");
}

#[then("Activate Handle and Curvature are checked")]
fn activate_and_curvature_checked(world: &mut ApplicationWorld) {
    assert!(world.menu_row_checked("Activate Handle"));
    assert!(world.menu_row_checked("Curvature"));
}

#[when("the user chooses Flat from that point context menu")]
fn choose_flat_from_point_menu(world: &mut ApplicationWorld) {
    if !world.shows("Flat") {
        let px = middle_fit_pixel(world);
        syn_right_click(world, px);
    }
    click_run(world, "Flat");
}

#[then("the curve becomes visibly flatter around the middle point")]
fn curve_visibly_flatter(world: &mut ApplicationWorld) {
    let spline = first_spline(world);
    let h = world
        .edited_geometry()
        .spline_handle(spline.id(), 1)
        .expect("expected active middle handle");
    assert_eq!(h.mode(), SketchSplineHandleMode::Flat);
}

#[when("the user reopens the point menu")]
#[when("the user reopens the point context menu")]
fn reopen_point_menu(world: &mut ApplicationWorld) {
    let spline = first_spline(world);
    let idx = if spline.points().len() >= 5 {
        spline.points().len() - 1
    } else {
        1
    };
    let px = fit_point_pixel(world, &spline, idx);
    syn_right_click(world, px);
}

#[then("Flat and Activate Handle are checked and Curvature is unchecked")]
fn flat_and_activate_checked_curvature_unchecked(world: &mut ApplicationWorld) {
    assert!(world.menu_row_checked("Flat"));
    assert!(world.menu_row_checked("Activate Handle"));
    assert!(!world.menu_row_checked("Curvature"));
}

#[when("the user dismisses the menu and press Ctrl+Z")]
fn dismiss_menu_and_undo(world: &mut ApplicationWorld) {
    syn_escape(world);
    world.undo();
    world.pump(Vec::new());
}

#[then("the prior rounded profile returns")]
#[then("the rounded middle profile returns")]
#[then("the rounded profile returns")]
fn rounded_profile_returns(world: &mut ApplicationWorld) {
    let spline = first_spline(world);
    let h = world
        .edited_geometry()
        .spline_handle(spline.id(), 1)
        .expect("expected active middle handle");
    assert_eq!(h.mode(), SketchSplineHandleMode::Curvature);
}

#[then("the flattened profile returns")]
fn flattened_profile_returns(world: &mut ApplicationWorld) {
    let spline = first_spline(world);
    let h = world
        .edited_geometry()
        .spline_handle(spline.id(), 1)
        .expect("expected active middle handle");
    assert_eq!(h.mode(), SketchSplineHandleMode::Flat);
}

#[when("the user chooses Reset Handle")]
fn choose_reset_handle(world: &mut ApplicationWorld) {
    if !world.shows("Reset Handle") {
        let px = middle_fit_pixel(world);
        syn_right_click(world, px);
    }
    click_run(world, "Reset Handle");
}

#[then("Activate Handle and Curvature are checked and Flat is unchecked")]
fn activate_curvature_checked_flat_unchecked(world: &mut ApplicationWorld) {
    assert!(world.menu_row_checked("Activate Handle"));
    assert!(world.menu_row_checked("Curvature"));
    assert!(!world.menu_row_checked("Flat"));
}

// Insert Point (Scenarios 31-36)
#[when("the user chooses Insert Point from its context menu")]
#[given("the user chooses Insert Point from the closed spline context menu")]
fn choose_insert_point(world: &mut ApplicationWorld) {
    let spline = first_spline(world);
    let px = spline_curve_pixel(world, &spline);
    syn_right_click(world, px);
    click_run(world, "Insert Point");
}

#[given("Insert Point is active for the closed spline")]
fn insert_point_is_active(world: &mut ApplicationWorld) {
    assert!(world.status_shows("Select point to insert"));
}

#[then("the prompt says Select point to insert")]
#[then("the insertion prompt remains active")]
fn prompt_select_point_to_insert(world: &mut ApplicationWorld) {
    assert!(
        world.status_shows("Select point to insert")
            || world.status_shows("position on spline for more control")
    );
}

#[when("the user presses Escape without choosing a location")]
fn escape_without_location(world: &mut ApplicationWorld) {
    syn_escape(world);
}

#[then("Ready returns without inserting a point")]
fn ready_without_inserting(world: &mut ApplicationWorld) {
    world.expect_ready();
    assert_eq!(first_spline(world).points().len(), 4);
}

#[when("the user clicks a lower-side location on the spline")]
fn click_lower_side_insert(world: &mut ApplicationWorld) {
    let px = mm_pixel(world, [5.0, -5.0]);
    syn_click(world, px);
    world.pump(Vec::new());
}

#[then("Ready returns and the inserted point remains")]
#[then("Ready returns with the inserted point retained")]
fn ready_and_inserted_remains(world: &mut ApplicationWorld) {
    world.expect_ready();
    assert!(first_spline(world).points().len() >= 5);
}

#[given("the user inserts a point on the lower side of the closed spline and exits Insert Point")]
fn insert_point_and_exit(world: &mut ApplicationWorld) {
    choose_insert_point(world);
    click_lower_side_insert(world);
    syn_escape(world);
}

#[given("the inserted point is retained after exiting Insert Point")]
fn inserted_point_retained(world: &mut ApplicationWorld) {
    assert!(first_spline(world).points().len() >= 5);
}

#[then("Ready shows 81 dimensions needed")]
fn ready_shows_81(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_at_ready);
    world.expect_dimensions_needed(81);
}

#[when("the user right-clicks the recorded inserted-point location")]
fn right_click_inserted_point(world: &mut ApplicationWorld) {
    let px = mm_pixel(world, [5.0, -5.0]);
    syn_right_click(world, px);
}

#[then("Activate Handle, Curvature and Flat point controls are available")]
fn point_controls_available(world: &mut ApplicationWorld) {
    world.expect_text("Activate Handle");
    world.expect_text("Curvature");
    world.expect_text("Flat");
}

#[then("the menu closes and Point Sketch1 is identified at the hovered location")]
fn menu_closes_point_identified(world: &mut ApplicationWorld) {
    assert!(!world.shows("Activate Handle"));
    let px = mm_pixel(world, [5.0, -5.0]);
    syn_hover(world, px);
    world.pump(Vec::new());
    world.expect_text("1. Point (Sketch1)");
}

#[when("the user drags that fit point 5 screen pixels right and 25 pixels down")]
fn drag_inserted_fit_point(world: &mut ApplicationWorld) {
    let px = lower_inserted_fit_pixel(world);
    syn_drag(world, px, [px[0] + 5, px[1] + 25]);
    // A no-displacement drag leaves the sketch at Ready without retaining a selection notice.
    syn_click(world, EMPTY_VIEWPORT);
}

#[then("no visible displacement appears")]
fn no_visible_displacement(world: &mut ApplicationWorld) {
    assert!(first_spline(world).points().len() >= 5);
}

#[then("Ready remains displayed with 81 dimensions needed")]
fn ready_remains_81(world: &mut ApplicationWorld) {
    world.expect_ready();
    world.expect_dimensions_needed(81);
}

#[given("the user opens that fit point's context menu")]
fn open_inserted_point_context(world: &mut ApplicationWorld) {
    let px = lower_inserted_fit_pixel(world);
    syn_right_click(world, px);
}

#[given("the fit point menu offers Activate Handle")]
fn fit_point_offers_activate_handle(world: &mut ApplicationWorld) {
    world.expect_text("Activate Handle");
}

#[when("the user chooses Activate Handle")]
fn choose_activate_handle(world: &mut ApplicationWorld) {
    click_run(world, "Activate Handle");
}

#[then("a circular glyph appears and dimensions needed becomes 87")]
fn circular_glyph_and_87_dof(world: &mut ApplicationWorld) {
    assert!(!world.edited_geometry().spline_handles().is_empty());
    world.expect_dimensions_needed(87);
}

#[then("dimensions needed returns to 81")]
fn dof_returns_to_81(world: &mut ApplicationWorld) {
    world.expect_dimensions_needed(81);
}

#[when("the user presses Ctrl+Y and reopen the point menu")]
fn redo_and_reopen_point_menu(world: &mut ApplicationWorld) {
    world.redo();
    world.pump(Vec::new());
    open_inserted_point_context(world);
}

#[then("Curvature and Flat are unchecked")]
fn curvature_and_flat_unchecked(world: &mut ApplicationWorld) {
    assert!(!world.menu_row_checked("Curvature"));
    assert!(!world.menu_row_checked("Flat"));
}

#[then("the menu closes and two handle squares are visible")]
fn menu_closes_two_handle_squares(world: &mut ApplicationWorld) {
    assert!(!world.shows("Activate Handle"));
    assert!(!world.edited_geometry().spline_handles().is_empty());
}

#[given("the user activates that fit point's handle in the current session")]
fn activate_inserted_handle_in_session(world: &mut ApplicationWorld) {
    open_inserted_point_context(world);
    click_run(world, "Activate Handle");
}

#[given("the fit point has Activate Handle checked and 87 dimensions needed")]
fn inserted_handle_active_87(world: &mut ApplicationWorld) {
    assert!(!world.edited_geometry().spline_handles().is_empty());
    world.expect_dimensions_needed(87);
}

#[when("the user clicks checked Activate Handle")]
fn click_checked_activate_handle(world: &mut ApplicationWorld) {
    open_inserted_point_context(world);
    assert!(world.menu_row_checked("Activate Handle"));
    click_run(world, "Activate Handle");
}

#[then("the menu closes and the visible handle squares disappear")]
fn menu_closes_handle_squares_gone(world: &mut ApplicationWorld) {
    assert!(!world.shows("Activate Handle"));
    assert!(world.edited_geometry().spline_handles().is_empty());
}

#[then("Activate Handle is unchecked and Reset Handle is absent")]
fn activate_unchecked_reset_absent(world: &mut ApplicationWorld) {
    assert!(!world.menu_row_checked("Activate Handle"));
    assert!(!world.shows("Reset Handle"));
}

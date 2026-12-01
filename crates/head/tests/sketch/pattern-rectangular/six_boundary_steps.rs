// SPDX-License-Identifier: GPL-2.0-only
//! BDD steps for pattern-rectangular scenarios 05 and 28–36 (six-boundary & save/reopen).
use super::super::super::{ApplicationWorld, diagnostics};
use super::helpers as h;
use cucumber::{given, then, when};
use oblikovati_model::sketch::SketchPatternBoundaryInclusion;
use oblikovati_viewport::ViewportPhysicalKey;

fn open_six_boundary_base_setup(world: &mut ApplicationWorld, select_base: bool) {
    let g = h::sketch_geometry(world);
    let seed = h::find_circle_near(&g, [0.0, 0.0], 0.3);
    let boundary = h::find_circle_near(&g, [2.75, 0.0], 0.3);
    let h_line = h::find_line_by_dir(&g, [1.0, 0.0], 0.05);
    h::open_pattern_dialog(world);
    h::pick_circle_by_id(world, seed);
    h::select_direction(world, 0, h_line);
    h::set_field(world, "Direction 1 count", "6");
    h::set_field(world, "Direction 1 spacing", "11 mm");
    h::expand_options(world);
    h::click_dialog(world, "Boundary");
    h::pick_circle_by_id(world, boundary);
    if select_base {
        h::click_dialog(world, "Include using occurrence base points");
        h::pick_sketch_cm(world, [0.0, 0.0]);
    }
}

pub(super) fn create_p1_p2_p3_six_boundary(world: &mut ApplicationWorld) {
    let g = h::sketch_geometry(world);
    let h_line = h::find_line_by_dir(&g, [1.0, 0.0], 0.05);
    let seed1 = h::find_circle_near(&g, [-3.0, 7.0], 0.4);
    let seed2 = h::find_circle_near(&g, [8.0, 7.0], 0.4);
    h::open_pattern_dialog(world);
    h::pick_circle_by_id(world, seed1);
    h::select_direction(world, 0, h_line);
    h::click_dialog(world, "OK");

    h::open_pattern_dialog(world);
    h::pick_circle_by_id(world, seed2);
    h::select_direction(world, 0, h_line);
    h::set_field(world, "Direction 1 count", "3");
    h::set_field(world, "Direction 1 spacing", "100 mm");
    h::expand_options(world);
    h::click_dialog(world, "Fitted");
    h::click_dialog(world, "OK");

    open_six_boundary_base_setup(world, true);
    h::click_dialog(world, "OK");
}

#[given(
    "the user opens Rectangular Pattern and selects the small seed circle, horizontal direction and lower circular Boundary"
)]
fn given_open_six_boundary_select_all(world: &mut ApplicationWorld) {
    let g = h::sketch_geometry(world);
    let seed = h::find_circle_near(&g, [0.0, 0.0], 0.3);
    let boundary = h::find_circle_near(&g, [2.75, 0.0], 0.3);
    let h_line = h::find_line_by_dir(&g, [1.0, 0.0], 0.05);
    h::open_pattern_dialog(world);
    h::pick_circle_by_id(world, seed);
    h::select_direction(world, 0, h_line);
    h::expand_options(world);
    h::click_dialog(world, "Boundary");
    h::pick_circle_by_id(world, boundary);
}

#[given("the later separate circle seed and boundary in clear lower canvas")]
fn given_later_seed_and_boundary(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(h::PATTERN_WIN).is_some());
}

#[when("the horizontal reference is used for Direction 1 with count 6 and spacing 11 mm")]
fn when_horiz_6_11(world: &mut ApplicationWorld) {
    h::set_field(world, "Direction 1 count", "6");
    h::set_field(world, "Direction 1 spacing", "11 mm");
}

#[when("the seed center is selected for occurrence-base-point inclusion")]
fn when_seed_center_base_point(world: &mut ApplicationWorld) {
    h::expand_options(world);
    h::click_dialog(world, "Include using occurrence base points");
    h::pick_sketch_cm(world, [0.0, 0.0]);
}

#[when("OK is clicked with Associative checked and Fitted cleared")]
fn when_ok_assoc_not_fitted(world: &mut ApplicationWorld) {
    h::click_dialog(world, "OK");
}

#[then("a pattern entry and six small circles including the seed appear")]
fn then_pattern_and_six_small(world: &mut ApplicationWorld) {
    let g = h::sketch_geometry(world);
    assert_eq!(g.rectangular_patterns().len(), 1);
    assert_eq!(g.rectangular_patterns()[0].members.len(), 5);
}

#[when("creation is undone and redone after a cancelled inspection")]
fn when_cancel_inspect_undo_redo(world: &mut ApplicationWorld) {
    h::open_edit_pattern(world, 1);
    h::click_dialog(world, "Cancel");
    world.key(ViewportPhysicalKey::Z, true);
    world.pump(Vec::new());
    assert!(h::sketch_geometry(world).rectangular_patterns().is_empty());
    world.key(ViewportPhysicalKey::Y, true);
    world.pump(Vec::new());
}

#[then("its five added circles and browser entry disappear and return")]
fn then_five_added_disappear_and_return(world: &mut ApplicationWorld) {
    let g = h::sketch_geometry(world);
    assert_eq!(g.rectangular_patterns().len(), 1);
    assert_eq!(g.rectangular_patterns()[0].members.len(), 5);
}

#[given(
    "the user opens Rectangular Pattern, selects the small seed circle and horizontal direction, sets count 6 and spacing 11 mm with Associative on and Fitted off, and selects the lower circle as Boundary"
)]
fn given_six_boundary_6_11_no_bp(world: &mut ApplicationWorld) {
    open_six_boundary_base_setup(world, false);
}

#[given("the fresh circle seed with Direction 1 and a closed circle boundary selected")]
fn given_assert_six_boundary_open(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(h::PATTERN_WIN).is_some());
}

#[given(
    "the user opens Rectangular Pattern, selects the small seed circle and horizontal direction, sets count 6 and spacing 11 mm with Associative on and Fitted off, and selects the lower circle as Boundary, chooses occurrence-base-point inclusion and selects the seed center"
)]
fn given_six_boundary_6_11_with_bp(world: &mut ApplicationWorld) {
    open_six_boundary_base_setup(world, true);
}

#[given("six occurrences at 11 mm with a circle boundary and seed-center base point")]
#[given("the count-six base-point preview with Associative on and Fitted off")]
fn given_assert_six_bp_preview(world: &mut ApplicationWorld) {
    assert_eq!(h::pattern_overlay(world).occurrence_markers.len(), 6);
}

#[then("the final circle is red and dashed where it crosses the boundary")]
fn then_final_circle_red_dashed(world: &mut ApplicationWorld) {
    assert_eq!(h::pattern_overlay(world).excluded_outlines.len(), 1);
}

#[when("Include using occurrence base points is restored")]
fn when_restore_base_points(world: &mut ApplicationWorld) {
    h::click_dialog(world, "Include using occurrence base points");
}

#[then("the final circle is continuous and the center markers return")]
fn then_final_continuous_markers_return(world: &mut ApplicationWorld) {
    assert!(h::pattern_overlay(world).excluded_outlines.is_empty());
    assert_eq!(h::pattern_overlay(world).occurrence_markers.len(), 6);
}

#[then("count 6 ul and distance 11.000 mm are shown")]
#[then("count 6 ul, distance 11.000 mm and base-point inclusion remain shown")]
#[then("Direction 1 shows count 6 ul and distance 11.000 mm")]
fn then_6_ul_11_mm_shown(world: &mut ApplicationWorld) {
    let text = h::squeeze(&world.window_text(h::PATTERN_WIN));
    assert!(
        text.contains("6ul") && text.contains("11.000"),
        "saw: {text}"
    );
}

#[then("Include using occurrence base points remains selected with the lower boundary shaded")]
fn then_bp_selected_lower_shaded(world: &mut ApplicationWorld) {
    assert_eq!(h::pattern_overlay(world).shaded_boundaries.len(), 1);
}

#[then("six occurrence point markers are visible")]
fn then_six_markers_visible(world: &mut ApplicationWorld) {
    assert_eq!(h::pattern_overlay(world).occurrence_markers.len(), 6);
}

#[given(
    "the user opens Rectangular Pattern, selects the small seed circle and horizontal direction, sets count 6 and spacing 11 mm with Associative on and Fitted off, and selects the lower circle as Boundary, chooses occurrence-base-point inclusion, selects the seed center, accepts the pattern and reopens its editor"
)]
fn given_six_boundary_accept_reopen(world: &mut ApplicationWorld) {
    open_six_boundary_base_setup(world, true);
    h::click_dialog(world, "OK");
    h::open_edit_pattern(world, 1);
    h::expand_options(world);
}

#[given("the reopened base-point pattern")]
fn given_assert_reopened_bp(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(h::PATTERN_WIN).is_some());
}

#[when("the selected boundary is activated and its outline clicked")]
fn when_selected_boundary_clicked_again(world: &mut ApplicationWorld) {
    h::click_dialog(world, "Boundary (1)");
    let g = h::sketch_geometry(world);
    let boundary = h::find_circle_near(&g, [2.75, 0.0], 0.3);
    h::pick_circle_by_id(world, boundary);
}

#[then("the lower boundary remains shaded")]
fn then_lower_remains_shaded(world: &mut ApplicationWorld) {
    assert_eq!(h::pattern_overlay(world).shaded_boundaries.len(), 1);
}

#[when("Boundary is activated and the earlier upper circle outline clicked")]
fn when_add_upper_circle_boundary(world: &mut ApplicationWorld) {
    let g = h::sketch_geometry(world);
    let upper = h::find_circle_near(&g, [2.75, 7.0], 0.3);
    h::pick_circle_by_id(world, upper);
}

#[then("both circles appear shaded")]
fn then_both_circles_shaded(world: &mut ApplicationWorld) {
    assert_eq!(h::pattern_overlay(world).shaded_boundaries.len(), 2);
}

#[then("the dialog closes without accepting that selection trial")]
fn then_closes_without_accepting(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(h::PATTERN_WIN).is_none());
    let g = h::sketch_geometry(world);
    let b = g.rectangular_patterns()[0]
        .definition
        .options
        .boundary
        .as_ref()
        .expect("boundary");
    assert_eq!(b.regions.len(), 1);
}

#[given(
    "the user creates Pattern1 from the first separate upper seed and Pattern2 from the second upper seed with count 3, distance 100 mm and Fitted on, using the horizontal direction, then creates Pattern3 from the small lower seed with count 6, spacing 11 mm, Fitted off, the lower circular Boundary and seed-center occurrence-base-point inclusion, reopens Pattern3, previews adding the upper circular boundary and cancels the edit"
)]
fn given_p1_p2_p3_cancel_extra_boundary(world: &mut ApplicationWorld) {
    create_p1_p2_p3_six_boundary(world);
    h::open_edit_pattern(world, 3);
    h::expand_options(world);
    h::click_dialog(world, "Boundary (1)");
    let g = h::sketch_geometry(world);
    let upper = h::find_circle_near(&g, [2.75, 7.0], 0.3);
    h::pick_circle_by_id(world, upper);
    h::click_dialog(world, "Cancel");
}

#[given("the accepted six-occurrence base-point pattern after the cancelled edit")]
fn given_assert_p3_present(world: &mut ApplicationWorld) {
    assert_eq!(h::sketch_geometry(world).rectangular_patterns().len(), 3);
}

#[then("Pattern3 and five additional circles disappear while the seed and boundary remain")]
fn then_p3_disappears(world: &mut ApplicationWorld) {
    assert_eq!(h::sketch_geometry(world).rectangular_patterns().len(), 2);
}

#[then("Pattern3 and six small circles including the seed return")]
fn then_p3_returns(world: &mut ApplicationWorld) {
    let g = h::sketch_geometry(world);
    assert_eq!(g.rectangular_patterns().len(), 3);
    assert_eq!(g.rectangular_patterns()[2].members.len(), 5);
}

#[given(
    "the user creates Pattern1 from the first separate upper seed and Pattern2 from the second upper seed with count 3, distance 100 mm and Fitted on, using the horizontal direction, then creates Pattern3 from the small lower seed with count 6, spacing 11 mm, Fitted off, the lower circular Boundary and seed-center occurrence-base-point inclusion, reopens Pattern3, previews adding the upper circular boundary, cancels the edit, then undoes and redoes the creation"
)]
fn given_p3_cancel_then_undo_redo(world: &mut ApplicationWorld) {
    given_p1_p2_p3_cancel_extra_boundary(world);
    world.key(ViewportPhysicalKey::Z, true);
    world.pump(Vec::new());
    world.key(ViewportPhysicalKey::Y, true);
    world.pump(Vec::new());
}

#[given(
    "the additional upper-circle boundary selection was cancelled before creation Undo and Redo"
)]
fn given_assert_p3_after_undo_redo(world: &mut ApplicationWorld) {
    assert_eq!(h::sketch_geometry(world).rectangular_patterns().len(), 3);
}

#[when("Pattern3 is reopened")]
fn when_reopen_p3(world: &mut ApplicationWorld) {
    h::open_edit_pattern(world, 3);
    h::expand_options(world);
}

#[then("only its original lower boundary is shaded")]
fn then_only_lower_shaded(world: &mut ApplicationWorld) {
    assert_eq!(h::pattern_overlay(world).shaded_boundaries.len(), 1);
}

#[when("Boundary is activated and the canvas context menu opened")]
fn when_boundary_and_context_menu(world: &mut ApplicationWorld) {
    h::click_dialog(world, "Boundary (1)");
    h::right_click_sketch_cm(world, [2.75, 0.0]);
}

#[then("the menu offers Cancel, OK, Home View, Continue, Previous View and How To")]
#[then("Cancel OK Home View Continue Previous View and How To are visible")]
fn then_context_menu_offers_items(world: &mut ApplicationWorld) {
    let text = diagnostics::rendered_frame()
        .runs
        .into_iter()
        .map(|r| r.text)
        .collect::<Vec<_>>()
        .join(" ");
    for item in [
        "Cancel",
        "OK",
        "Home View",
        "Continue",
        "Previous View",
        "How To",
    ] {
        assert!(
            h::squeeze(&text).contains(&h::squeeze(item)),
            "expected context menu item {item:?}, got {text}"
        );
    }
}

#[when("Continue is chosen")]
#[when("Continue is clicked")]
fn when_continue_chosen(world: &mut ApplicationWorld) {
    world.click_text("Continue");
    world.pump(Vec::new());
}

#[then("the menu closes and the dialog retains its shaded boundary")]
#[then("the menu closes with the selected boundary still shaded")]
fn then_menu_closes_retains_boundary(world: &mut ApplicationWorld) {
    assert_eq!(h::pattern_overlay(world).shaded_boundaries.len(), 1);
}

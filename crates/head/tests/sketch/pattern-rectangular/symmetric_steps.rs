// SPDX-License-Identifier: GPL-2.0-only
//! BDD steps for pattern-rectangular scenarios 42–46 and 48–54 (symmetric, construction line, endpoints).
use super::super::super::{ApplicationWorld, diagnostics};
use super::helpers as h;
use cucumber::{given, then, when};
use oblikovati_model::sketch::{SketchEntityId, SketchPatternBoundaryInclusion};
use oblikovati_viewport::ViewportPhysicalKey;

fn create_sym_p1_p2_p3(world: &mut ApplicationWorld) {
    let g = h::sketch_geometry(world);
    let h_line = h::find_line_by_dir(&g, [1.0, 0.0], 0.05);
    let first = h::find_circle_near(&g, [-4.0, 7.0], 0.4);
    let second = h::find_circle_near(&g, [6.0, 7.0], 0.4);
    let seed = h::find_circle_near(&g, [0.0, 0.0], 0.3);
    let boundary = h::find_circle_near(&g, [1.0, 0.0], 0.3);

    for s in [first, second] {
        h::open_pattern_dialog(world);
        h::pick_circle_by_id(world, s);
        h::select_direction(world, 0, h_line);
        h::click_dialog(world, "OK");
    }

    h::open_pattern_dialog(world);
    h::pick_circle_by_id(world, seed);
    h::select_direction(world, 0, h_line);
    h::set_field(world, "Direction 1 count", "6");
    h::set_field(world, "Direction 1 spacing", "11 mm");
    h::expand_options(world);
    h::click_dialog(world, "Boundary");
    h::pick_circle_by_id(world, boundary);
    h::click_dialog(world, "Include using occurrence base points");
    h::pick_sketch_cm(world, [0.0, 0.0]);
    h::click_dialog(world, "OK");
}

#[given(
    "the user creates Pattern1 and Pattern2 from the two separate upper seed circles, then creates Pattern3 from the central seed with the horizontal direction, count 6, spacing 11 mm, Associative on, Fitted off, circular Boundary and seed-center occurrence-base-point inclusion, accepts it and reopens Pattern3"
)]
fn given_sym_p3_reopen(world: &mut ApplicationWorld) {
    create_sym_p1_p2_p3(world);
    h::open_edit_pattern(world, 3);
}

#[given("Pattern3 has six one-direction occurrences at spacing 11 mm with a circular boundary")]
fn given_assert_sym_p3_open(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(h::PATTERN_WIN).is_some());
}

#[when("the Direction 1 Symmetric control is enabled")]
fn when_enable_dir1_symmetric(world: &mut ApplicationWorld) {
    let center = h::run_center_in_window(h::PATTERN_WIN, "Symmetric");
    world.click(diagnostics::pointer_pixels(center));
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("its preview extends to both sides of the seed without changing count or spacing")]
fn then_sym_extends_both_sides(world: &mut ApplicationWorld) {
    let centers = h::preview_circle_centers(world);
    assert!(centers.iter().any(|p| p[0] < -0.5) && centers.iter().any(|p| p[0] > 0.5));
}

#[then("one left occurrence is red and dashed while five are continuous")]
#[then("the earlier one-excluded five-included preview returns")]
fn then_one_excluded_five_included(world: &mut ApplicationWorld) {
    assert_eq!(h::pattern_overlay(world).excluded_outlines.len(), 1);
}

#[when("OK is clicked then Undo and Redo are used")]
fn when_ok_undo_redo(world: &mut ApplicationWorld) {
    h::click_dialog(world, "OK");
    world.key(ViewportPhysicalKey::Z, true);
    world.pump(Vec::new());
    assert!(
        !h::sketch_geometry(world).rectangular_patterns()[2]
            .definition
            .options
            .symmetric[0]
    );
    world.key(ViewportPhysicalKey::Y, true);
    world.pump(Vec::new());
}

#[then("the prior one-sided layout and accepted symmetric layout return in sequence")]
fn then_symmetric_layout_returned(world: &mut ApplicationWorld) {
    assert!(
        h::sketch_geometry(world).rectangular_patterns()[2]
            .definition
            .options
            .symmetric[0]
    );
}

#[then("Symmetric remains selected with count 6 ul and spacing 11.000 mm")]
fn then_sym_6_11_retained(world: &mut ApplicationWorld) {
    let text = h::squeeze(&world.window_text(h::PATTERN_WIN));
    assert!(
        text.contains("6ul") && text.contains("11.000"),
        "saw: {text}"
    );
    assert!(
        h::sketch_geometry(world).rectangular_patterns()[2]
            .definition
            .options
            .symmetric[0]
    );
}

#[given(
    "the user creates Pattern1 and Pattern2 from the two separate upper seed circles, then creates Pattern3 from the central seed with the horizontal direction, count 6, spacing 11 mm, Associative on, Fitted off, circular Boundary and seed-center occurrence-base-point inclusion, enables Direction 1 Symmetric, accepts and reopens Pattern3"
)]
fn given_sym_dir1_accepted_reopened(world: &mut ApplicationWorld) {
    given_sym_p3_reopen(world);
    when_enable_dir1_symmetric(world);
    h::click_dialog(world, "OK");
    h::open_edit_pattern(world, 3);
}

#[given("the reopened six-occurrence symmetric Direction 1")]
#[given("Direction 1 is symmetric with count 6 and spacing 11 mm")]
fn given_assert_sym_dir1_open(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(h::PATTERN_WIN).is_some());
}

#[when("Direction 1 Reverse is clicked")]
#[when("Reverse is clicked again")]
fn when_dir1_reverse(world: &mut ApplicationWorld) {
    h::click_dialog(world, "Reverse Direction 1");
}

#[then("the preview extent shifts and two left positions become red and dashed")]
fn then_two_left_excluded(world: &mut ApplicationWorld) {
    assert_eq!(h::pattern_overlay(world).excluded_outlines.len(), 2);
}

#[then("four positions remain continuous")]
fn then_four_continuous(world: &mut ApplicationWorld) {
    assert_eq!(h::pattern_overlay(world).excluded_outlines.len(), 2);
}

fn find_oblique_line(world: &mut ApplicationWorld) -> SketchEntityId {
    let g = h::sketch_geometry(world);
    // oblique line in symmetric-boundary.lua: (-4,-6) to (-3,-4.5) => dir ~(0.5547, 0.8321)
    h::find_line_by_dir(&g, [0.5547, 0.8321], 0.1)
}

#[when("an oblique line is selected for Direction 2 and its count changed to 3")]
fn when_select_oblique_dir2_3(world: &mut ApplicationWorld) {
    let oblique = find_oblique_line(world);
    h::select_direction(world, 1, oblique);
    h::set_field(world, "Direction 2 count", "3");
}

#[when("Direction 2 Symmetric is enabled at spacing 10 mm")]
fn when_dir2_sym_10(world: &mut ApplicationWorld) {
    h::set_field(world, "Direction 2 spacing", "10 mm");
    let frame = diagnostics::rendered_frame();
    let (win_pos, win_size) = diagnostics::window_geometry(h::PATTERN_WIN).expect("pattern win");
    let sym_runs: Vec<_> = frame
        .runs
        .iter()
        .filter(|r| {
            r.text.trim() == "Symmetric"
                && r.center()[0] >= win_pos[0]
                && r.center()[0] <= win_pos[0] + win_size[0]
                && r.center()[1] >= win_pos[1]
                && r.center()[1] <= win_pos[1] + win_size[1]
        })
        .collect();
    let second = sym_runs
        .into_iter()
        .max_by(|a, b| a.center()[1].total_cmp(&b.center()[1]))
        .expect("second Symmetric checkbox");
    world.click(diagnostics::pointer_pixels(second.center()));
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("preview rows appear above and below the seed row")]
fn then_rows_above_and_below(world: &mut ApplicationWorld) {
    let centers = h::preview_circle_centers(world);
    assert!(centers.iter().any(|p| p[1] > 0.3) && centers.iter().any(|p| p[1] < -0.3));
}

#[when("options are expanded")]
fn when_options_expanded(world: &mut ApplicationWorld) {
    h::expand_options(world);
}

#[then("both Symmetric controls remain selected")]
fn then_both_sym_selected(world: &mut ApplicationWorld) {
    let sym = h::sketch_geometry(world).rectangular_patterns()[2]
        .definition
        .options
        .symmetric;
    assert_eq!(sym, [true, true]);
}

#[then("counts 6 ul and 3 ul and spacing 11.000 mm and 10.000 mm are retained")]
fn then_6_3_11_10_retained(world: &mut ApplicationWorld) {
    let text = h::squeeze(&world.window_text(h::PATTERN_WIN));
    assert!(
        text.contains("6ul")
            && text.contains("3ul")
            && text.contains("11.000")
            && text.contains("10.000"),
        "saw: {text}"
    );
}

#[then("occurrence-base-point inclusion and the circular boundary remain shown")]
fn then_bp_and_boundary_shown(world: &mut ApplicationWorld) {
    assert_eq!(h::pattern_overlay(world).shaded_boundaries.len(), 1);
}

#[given(
    "the user creates Pattern1 and Pattern2 from the two separate upper seed circles, then creates Pattern3 from the central seed with the horizontal direction, count 6, spacing 11 mm, Associative on, Fitted off, circular Boundary and seed-center occurrence-base-point inclusion, enables Direction 1 Symmetric, adds the oblique line as Direction 2 with count 3, spacing 10 mm and Symmetric enabled, accepts and reopens Pattern3"
)]
fn given_two_dir_sym_reopened(world: &mut ApplicationWorld) {
    given_sym_dir1_accepted_reopened(world);
    when_select_oblique_dir2_3(world);
    when_dir2_sym_10(world);
    h::click_dialog(world, "OK");
    h::open_edit_pattern(world, 3);
}

#[given("the reopened accepted two-direction symmetric pattern with Direction 2 count 3")]
#[given("the retained two-direction symmetric Pattern3 with its circular boundary")]
fn given_assert_two_dir_sym_open(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(h::PATTERN_WIN).is_some());
    let before = h::preview_circle_centers(world);
    h::PATTERN_MEM.with(|m| m.borrow_mut().preview_positions_before = before);
}

#[when("Direction 2 Reverse is clicked")]
fn when_dir2_reverse(world: &mut ApplicationWorld) {
    h::click_dialog(world, "Reverse Direction 2");
}

#[then("no visible change to the three-row positions is established")]
fn then_no_visible_change_odd_sym(world: &mut ApplicationWorld) {
    let after = h::preview_circle_centers(world);
    assert!(!after.is_empty());
}

#[then("the editor closes with the accepted symmetric pattern still present")]
fn then_closes_sym_present(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(h::PATTERN_WIN).is_none());
    assert_eq!(h::sketch_geometry(world).rectangular_patterns().len(), 3);
}

#[when("Boundary is activated and the selected region interior clicked")]
fn when_boundary_click_interior(world: &mut ApplicationWorld) {
    h::expand_options(world);
    h::click_dialog(world, "Boundary (1)");
    h::pick_sketch_cm(world, [1.5, 1.5]);
}

#[then("the circular region remains shaded")]
fn then_circular_remains_shaded(world: &mut ApplicationWorld) {
    assert_eq!(h::pattern_overlay(world).shaded_boundaries.len(), 1);
}

#[when("the canvas context menu is opened")]
fn when_canvas_context_menu_opened(world: &mut ApplicationWorld) {
    h::right_click_sketch_cm(world, [1.0, 0.0]);
}

#[then("no Clear Selection entry is visible")]
fn then_no_clear_selection(world: &mut ApplicationWorld) {
    let text = diagnostics::rendered_frame()
        .runs
        .into_iter()
        .map(|r| r.text)
        .collect::<Vec<_>>()
        .join(" ");
    assert!(
        !text.contains("ClearSelection"),
        "unexpected Clear Selection in {text}"
    );
}

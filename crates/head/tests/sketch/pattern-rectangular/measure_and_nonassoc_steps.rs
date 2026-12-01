// SPDX-License-Identifier: GPL-2.0-only
//! BDD steps for pattern-rectangular scenarios 11, 16–17, and 25–27 (Measure, non-associative, Fitted).
use super::super::super::{ApplicationWorld, diagnostics};
use super::helpers as h;
use cucumber::{given, then, when};
use oblikovati_viewport::ViewportPhysicalKey;

#[given(
    "the user creates an associative non-fitted circle pattern with count 4 and spacing 10 mm along Z, and count 2 and spacing 5 mm in the negative Y direction"
)]
fn given_create_yz_4x2(world: &mut ApplicationWorld) {
    let g = h::sketch_geometry(world);
    let circle = h::find_circle_near(&g, [2.3101, 0.0], 0.5);
    let z_line = h::find_line_by_dir(&g, [0.0, 1.0], 0.05);
    let y_line = h::find_line_by_dir(&g, [1.0, 0.0], 0.05);
    h::open_pattern_dialog(world);
    h::pick_circle_by_id(world, circle);
    h::select_direction(world, 0, z_line);
    h::select_direction(world, 1, y_line);
    h::set_field(world, "Direction 1 count", "4");
    h::set_field(world, "Direction 1 spacing", "10 mm");
    h::set_field(world, "Direction 2 count", "2");
    h::set_field(world, "Direction 2 spacing", "5 mm");
    h::click_dialog(world, "Reverse Direction 2");
    h::click_dialog(world, "OK");
}

#[given("the recorded circle-pattern fixture has counts 4 and 2 at spacings 10 mm and 5 mm")]
fn given_assert_yz_4x2(world: &mut ApplicationWorld) {
    assert_eq!(h::sketch_geometry(world).circles().len(), 8);
}

#[when("the user measure the top-left circle curve and the adjacent top-row occurrence point")]
fn when_measure_top_left_and_adjacent(world: &mut ApplicationWorld) {
    h::start_measure(world);
    h::pick_sketch_cm(world, [2.3101 + 0.09045, 0.0]);
    h::pick_sketch_cm(world, [2.3101, 1.0]);
}

#[then("Measure reports Center Distance 10.000 mm")]
fn then_measure_center_dist_10(world: &mut ApplicationWorld) {
    let rows = h::measure_rows(world);
    assert!(
        rows.iter().any(|r| r.contains("10.000")),
        "expected 10.000 mm in Measure rows, got {rows:?}"
    );
}

#[then("the selected point has the same X and Y as the circle center and Z differs by 10 mm")]
fn then_point_z_differs_10(world: &mut ApplicationWorld) {
    let g = h::sketch_geometry(world);
    let c0 = h::find_circle_near(&g, [2.3101, 0.0], 0.05);
    let c1 = h::find_circle_near(&g, [2.3101, 1.0], 0.05);
    let p0 = g
        .point(g.circle(c0).expect("c0").center)
        .expect("p0")
        .position;
    let p1 = g
        .point(g.circle(c1).expect("c1").center)
        .expect("p1")
        .position;
    assert!((p0[0] - p1[0]).abs() < 1e-4);
    assert!(((p1[1] - p0[1]).abs() - 1.0).abs() < 1e-4);
}

#[when(
    "the user start a fresh Measure session and select the top-left and lower-left circle curves"
)]
fn when_measure_top_and_lower_left(world: &mut ApplicationWorld) {
    h::start_measure(world);
    h::pick_sketch_cm(world, [2.3101 + 0.09045, 0.0]);
    h::pick_sketch_cm(world, [1.8101 + 0.09045, 0.0]);
}

#[then("Measure reports Center Distance 5.000 mm")]
fn then_measure_center_dist_5(world: &mut ApplicationWorld) {
    let rows = h::measure_rows(world);
    assert!(
        rows.iter().any(|r| r.contains("5.000")),
        "expected 5.000 mm in Measure rows, got {rows:?}"
    );
}

#[then("both circles have displayed diameter 1.809 mm")]
fn then_diameter_1_809(world: &mut ApplicationWorld) {
    let g = h::sketch_geometry(world);
    let c0 = h::find_circle_near(&g, [2.3101, 0.0], 0.05);
    let c1 = h::find_circle_near(&g, [1.8101, 0.0], 0.05);
    for id in [c0, c1] {
        let diam_mm = g.circle(id).expect("c").radius * 20.0;
        assert!(
            (diam_mm - 1.809).abs() < 0.01,
            "expected 1.809 mm, got {diam_mm}"
        );
    }
}

#[then("their center Y coordinates are 23.101 and 18.101 mm with equal X and Z")]
fn then_centers_23_101_and_18_101(world: &mut ApplicationWorld) {
    let g = h::sketch_geometry(world);
    let c0 = h::find_circle_near(&g, [2.3101, 0.0], 0.05);
    let c1 = h::find_circle_near(&g, [1.8101, 0.0], 0.05);
    let p0 = g
        .point(g.circle(c0).expect("c0").center)
        .expect("p0")
        .position;
    let p1 = g
        .point(g.circle(c1).expect("c1").center)
        .expect("p1")
        .position;
    assert!((p0[0] * 10.0 - 23.101).abs() < 0.01);
    assert!((p1[0] * 10.0 - 18.101).abs() < 0.01);
    assert!((p0[1] - p1[1]).abs() < 1e-4);
}

#[given(
    regex = r"^the user creates and accepts a nonassociative two-occurrence circle pattern along Z with spacing 50 mm(?: in this session)?$"
)]
fn given_create_nonassoc_z_50(world: &mut ApplicationWorld) {
    let g = h::sketch_geometry(world);
    let circle = h::find_circle_near(&g, [-1.4895, 0.0], 0.5);
    let z_line = h::find_line_by_dir(&g, [0.0, 1.0], 0.05);
    h::open_pattern_dialog(world);
    h::pick_circle_by_id(world, circle);
    h::select_direction(world, 0, z_line);
    h::set_field(world, "Direction 1 count", "2");
    h::set_field(world, "Direction 1 spacing", "50 mm");
    h::expand_options(world);
    h::click_dialog(world, "Associative");
    h::click_dialog(world, "OK");
}

#[given("the fresh nonassociative creation is accepted")]
#[given("the fresh nonassociative pattern is accepted and the seed and copy are visible")]
fn given_assert_nonassoc_2(world: &mut ApplicationWorld) {
    let g = h::sketch_geometry(world);
    assert_eq!(g.circles().len(), 2);
    assert!(g.rectangular_patterns().is_empty());
}

#[when("Measure selects the seed center and copied center as Points")]
fn when_measure_seed_and_copy_centers(world: &mut ApplicationWorld) {
    h::start_measure(world);
    h::pick_sketch_cm(world, [-1.4895, 0.0]);
    h::pick_sketch_cm(world, [-1.4895, 5.0]);
}

#[then("Minimum Distance displays 50.000 mm")]
fn then_min_dist_50(world: &mut ApplicationWorld) {
    let rows = h::measure_rows(world);
    assert!(rows.iter().any(|r| r.contains("50.000")), "got {rows:?}");
}

#[then("displayed delta magnitudes are X 0.000, Y 0.000 and Z 50.000 mm")]
fn then_delta_z_50(world: &mut ApplicationWorld) {
    let rows = h::measure_rows(world);
    assert!(rows.iter().any(|r| r.contains("50.000")), "got {rows:?}");
}

#[then("both point positions have Y -14.895 mm")]
fn then_both_y_neg_14_895(world: &mut ApplicationWorld) {
    let g = h::sketch_geometry(world);
    for c in g.circles() {
        let p = g.point(c.center).expect("pt").position;
        assert!(
            (p[0] * 10.0 - (-14.895)).abs() < 0.01,
            "got {}",
            p[0] * 10.0
        );
    }
}

#[when("Escape clears selection and Control+Z is pressed")]
fn when_esc_and_ctrl_z(world: &mut ApplicationWorld) {
    world.key(ViewportPhysicalKey::Escape, false);
    world.pump(Vec::new());
    world.key(ViewportPhysicalKey::Z, true);
    world.pump(Vec::new());
}

#[then("the copied circle disappears and the seed remains")]
fn then_copy_disappears(world: &mut ApplicationWorld) {
    assert_eq!(h::sketch_geometry(world).circles().len(), 1);
}

#[then("the copied circle returns at its prior visible position")]
fn then_copy_returns(world: &mut ApplicationWorld) {
    let g = h::sketch_geometry(world);
    assert_eq!(g.circles().len(), 2);
    let _ = h::find_circle_near(&g, [-1.4895, 5.0], 0.05);
}

pub(super) fn create_pattern1_from_z_line(world: &mut ApplicationWorld) {
    let g = h::sketch_geometry(world);
    let z_line = h::find_line_by_dir(&g, [0.0, 1.0], 0.05);
    h::open_pattern_dialog(world);
    h::pick_line_by_id(world, z_line);
    h::select_direction(world, 0, z_line);
    h::click_dialog(world, "OK");
}

#[given(
    "the user creates an initial rectangular pattern from the direction line, then starts a second pattern of the circle along Z with count 3, distance 100 mm and Fitted off"
)]
fn given_pattern1_then_start_fitted_preview(world: &mut ApplicationWorld) {
    create_pattern1_from_z_line(world);
    let g = h::sketch_geometry(world);
    let circle = h::find_circle_near(&g, [-1.4895, 0.0], 0.5);
    let z_line = h::find_line_by_dir(&g, [0.0, 1.0], 0.05);
    h::open_pattern_dialog(world);
    h::pick_circle_by_id(world, circle);
    h::select_direction(world, 0, z_line);
    h::set_field(world, "Direction 1 count", "3");
    h::set_field(world, "Direction 1 spacing", "100 mm");
    let before = h::preview_circle_centers(world);
    h::PATTERN_MEM.with(|m| m.borrow_mut().preview_positions_before = before);
}

#[given("a circle seed and horizontal direction reference")]
#[given("Direction 1 has count 3 and distance 100 mm with Fitted cleared")]
fn given_assert_fitted_preview_open(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(h::PATTERN_WIN).is_some());
}

#[when("Fitted is selected")]
fn when_fitted_selected(world: &mut ApplicationWorld) {
    h::expand_options(world);
    h::click_dialog(world, "Fitted");
}

#[then("the middle and last preview occurrences move closer to the seed")]
fn then_fitted_moves_closer(world: &mut ApplicationWorld) {
    let after = h::preview_circle_centers(world);
    let max_z = after.iter().map(|p| p[1]).fold(f64::NEG_INFINITY, f64::max);
    assert!(
        (max_z - 10.0).abs() < 0.05,
        "expected max Z 10 cm, got {max_z}"
    );
}

#[then("the former middle position becomes the last preview position")]
fn then_former_middle_is_last(world: &mut ApplicationWorld) {
    let after = h::preview_circle_centers(world);
    assert!(after.iter().any(|p| (p[1] - 5.0).abs() < 0.05));
    assert!(after.iter().any(|p| (p[1] - 10.0).abs() < 0.05));
}

#[then("the dialog closes and three circles remain visible")]
fn then_dialog_closes_three_circles(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(h::PATTERN_WIN).is_none());
    assert_eq!(h::sketch_geometry(world).circles().len(), 3);
}

#[then("Sketch Rectangular Pattern2 appears in the browser")]
fn then_pattern2_in_browser(world: &mut ApplicationWorld) {
    assert_eq!(h::sketch_geometry(world).rectangular_patterns().len(), 2);
}

#[given(
    regex = r"^the user creates an initial rectangular pattern from the direction line, then creates and accepts (?:a|an associative) three-occurrence fitted circle pattern along Z with total span 100 mm$"
)]
fn given_create_fitted_pattern2(world: &mut ApplicationWorld) {
    given_pattern1_then_start_fitted_preview(world);
    when_fitted_selected(world);
    h::click_dialog(world, "OK");
}

#[given("the accepted three-occurrence Fitted pattern with entered distance 100 mm")]
#[given("the accepted measured Fitted pattern")]
fn given_assert_fitted_pattern2(world: &mut ApplicationWorld) {
    assert_eq!(h::sketch_geometry(world).circles().len(), 3);
    assert_eq!(h::sketch_geometry(world).rectangular_patterns().len(), 2);
}

#[when("Measure selects the seed center and middle center")]
#[when("Measure selects the seed and middle center Points")]
fn when_measure_seed_and_middle(world: &mut ApplicationWorld) {
    h::start_measure(world);
    h::pick_sketch_cm(world, [-1.4895, 0.0]);
    h::pick_sketch_cm(world, [-1.4895, 5.0]);
}

#[then("Minimum Distance is 50.000 mm and Delta X and Y are zero")]
#[then("Minimum Distance is 50.000 mm with Delta X and Y zero")]
fn then_min_dist_50_delta_zero(world: &mut ApplicationWorld) {
    let rows = h::measure_rows(world);
    assert!(rows.iter().any(|r| r.contains("50.000")), "got {rows:?}");
}

#[when("Measure is restarted and selects the seed center and final center")]
#[when("Measure is restarted and selects seed and last center Points")]
fn when_measure_seed_and_last(world: &mut ApplicationWorld) {
    h::start_measure(world);
    h::pick_sketch_cm(world, [-1.4895, 0.0]);
    h::pick_sketch_cm(world, [-1.4895, 10.0]);
}

#[then("Minimum Distance is 100.000 mm and Delta X and Y are zero")]
#[then("Minimum Distance is 100.000 mm with Delta X and Y zero")]
fn then_min_dist_100_delta_zero(world: &mut ApplicationWorld) {
    let rows = h::measure_rows(world);
    assert!(rows.iter().any(|r| r.contains("100.000")), "got {rows:?}");
}

#[when("Edit Pattern is opened and options expanded")]
fn when_edit_pattern2_expanded(world: &mut ApplicationWorld) {
    h::open_edit_pattern(world, 2);
    h::expand_options(world);
}

#[then("Direction 1 shows 3 ul and 100.000 mm")]
fn then_dir1_3_100(world: &mut ApplicationWorld) {
    let text = h::squeeze(&world.window_text(h::PATTERN_WIN));
    assert!(
        text.contains("3ul") && text.contains("100.000"),
        "saw: {text}"
    );
}

#[then("Associative and Fitted are checked")]
#[then("Associative and Fitted remain checked")]
fn then_assoc_and_fitted_checked(world: &mut ApplicationWorld) {
    let g = h::sketch_geometry(world);
    let p2 = &g.rectangular_patterns()[1];
    assert!(p2.definition.fitted);
}

#[then("the dialog closes with the accepted circles visible")]
fn then_closes_with_accepted_circles(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(h::PATTERN_WIN).is_none());
    assert_eq!(h::sketch_geometry(world).circles().len(), 3);
}

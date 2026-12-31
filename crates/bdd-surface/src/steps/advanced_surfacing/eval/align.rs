// SPDX-License-Identifier: GPL-2.0-only
//! Align surface steps (#4304). Each result is read from the control vertices (#4405).

use crate::{
    steps::{
        advanced_surfacing::{
            assertions::live_bodies,
            audit::notes::{recall, remember},
            edit_panel::{self, set_open_choice},
            eval::blackbox::assert_accessible_text_contains,
            geometry_probe::{Point3, distance, edge_samples, minus, nearest_on_face},
            joints::assert_curvature_with_others,
            ops::trim_stages::given_surface_trimmed_twice,
            shared::{add_named_feature, click_ui_widget, create_cv_curve},
            surfaces_ext::{
                orientation::add_facing,
                surface_edit::{cvs_of, face_spline},
            },
            tool_picks::{accept, assert_nothing_made, begin, made, pick_at},
            tool_windows::fill_field,
        },
        expect,
        part::panel_scroll::reveal,
        shell::open_pinned_in_live_window,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use serde_json::json;

const ALIGN: &str = "Surface.Align";
pub(crate) const PICKS: &str = "First and Second Surface";
const TWO_PATCHES: &str = "fixtures/cad/advanced-surfacing/two-patch-g0-gap.opd";
/// The middle in cm of P1, which stays, and of P2, which moves. They meet at x = 10 cm.
const MIDDLES: [Point3; 2] = [[5.0, 5.0, 0.0], [15.0, 5.0, 0.0]];
const NOTES: [&str; 2] = ["align-fixed-cvs", "align-moved-cvs"];
/// Largest distance in cm between two positions of one CV that did not move.
const SAME_CV_CM: f64 = 1e-6; // tol:display

/// The body and the face on one side of the shared edge.
fn side_face(world: &BddWorld, side: usize) -> (String, String) {
    let is_there = |(body, face): &(String, String)| {
        let cvs = cvs_of(face_spline(world, body, face));
        let x = cvs.iter().map(|at| at[0]).sum::<f64>() / cvs.len() as f64;
        (x > 10.0) == (side == 1)
    };
    let faces = live_bodies(world).into_iter().flat_map(|body| {
        let keys = body.face_keys.unwrap_or_default().into_iter();
        keys.map(move |face| (body.key.clone(), face))
    });
    // The fixture has both surfaces in one body, and the tool gives its result a new one.
    let found = faces.filter(is_there).last();
    found.unwrap_or_else(|| panic!("no surface on side {side} of x = 10 cm"))
}

/// The CVs of the surface on one side of the shared edge, row for row away from the edge.
fn side_cvs(world: &BddWorld, side: usize) -> Vec<Point3> {
    let (body, face) = side_face(world, side);
    cvs_of(face_spline(world, &body, &face))
}

fn keep_sides(world: &mut BddWorld) {
    for (side, note) in NOTES.iter().enumerate() {
        let cvs = side_cvs(world, side);
        remember(world, note, &cvs.concat());
    }
}

/// How far each CV of one side went, in the sequence of the CVs.
fn side_motion(world: &BddWorld, side: usize) -> Vec<Point3> {
    let before = recall(world, NOTES[side]);
    let (before, _) = before.as_chunks::<3>();
    let after = side_cvs(world, side);
    assert_eq!(before.len(), after.len(), "expected the same number of CVs");
    after
        .iter()
        .zip(before)
        .map(|(end, start)| minus(*end, *start))
        .collect()
}

fn is_moved(by: &Point3) -> bool {
    distance(*by, [0.0; 3]) > SAME_CV_CM
}

/// Open the panel for P1 and P2 of the fixture.
///
/// # Example
/// `open_align(world, "G2");`
pub(crate) fn open_align(world: &mut BddWorld, continuity: &str) {
    keep_sides(world);
    begin(world, ALIGN);
    set_open_choice(world, "Continuity", continuity);
}

/// Pick P2, which moves, and then P1, which stays.
///
/// # Example
/// `pick_sides(world);`
pub(crate) fn pick_sides(world: &mut BddWorld) {
    for middle in MIDDLES.into_iter().rev() {
        pick_at(world, PICKS, middle);
    }
    expect::field_value(world, PICKS, "2/2");
}

/// Open the document with P1 and P2.
///
/// # Example
/// `show_two_patches(world);`
pub(crate) fn show_two_patches(world: &mut BddWorld) {
    open_pinned_in_live_window(world, TWO_PATCHES);
}

fn preview_two_patches(world: &mut BddWorld, continuity: &str) {
    show_two_patches(world);
    open_align(world, continuity);
    pick_sides(world);
}

#[given("Align is active with Continuity G2 Curvature")]
fn given_align_g2_active(world: &mut BddWorld) {
    open_align(world, "G2");
}

/// The panel uses the shared edges without a change of its fields.
#[when("I select the shared edge of P2 and then the shared edge of P1")]
fn when_select_shared_edge_p2_then_p1(world: &mut BddWorld) {
    pick_sides(world);
    accept(world);
}

/// P2 has four rows of four CVs, and the last row is not at the shared edge.
#[then("P2's first three CV rows move so the shared edge is curvature continuous")]
fn then_p2_first_three_rows_g2(world: &mut BddWorld) {
    let moved = side_motion(world, 1);
    let (near, far) = moved.split_at(12);
    assert!(
        near.iter().any(is_moved),
        "no CV near the edge moved: {moved:?}"
    );
    assert!(!far.iter().any(is_moved), "the fourth row moved: {far:?}");
    let aligned = made(world);
    assert_curvature_with_others(world, &aligned, 1);
}

#[then("P1 is unchanged")]
fn then_p1_unchanged(world: &mut BddWorld) {
    let moved = side_motion(world, 0);
    assert!(!moved.iter().any(is_moved), "CVs of P1 moved: {moved:?}");
}

#[given("an align preview at G1 Tangent with Lock Position Row enabled")]
fn given_align_preview_g1_lock_pos_row(world: &mut BddWorld) {
    preview_two_patches(world, "G1");
    reveal(world, "Lock Position");
    click_ui_widget(world, "Lock Position");
    expect::widget_checked(world, &["Lock Position"], true);
}

#[when("I change Continuity to G2 Curvature")]
fn when_change_continuity_to_g2(world: &mut BddWorld) {
    set_open_choice(world, "Continuity", "G2");
    accept(world);
}

#[then("the edge CV row of the aligned surface does not move")]
fn then_edge_cv_row_does_not_move(world: &mut BddWorld) {
    let moved = side_motion(world, 1);
    assert!(!moved[..4].iter().any(is_moved), "{moved:?}");
    assert!(moved.iter().any(is_moved), "the alignment changed nothing");
}

#[given("Align is active with Alignment Type Project and the view vector")]
fn given_align_project_view_vector(world: &mut BddWorld) {
    open_pinned_in_live_window(world, TWO_PATCHES);
    let end = [
        [5.0, -3.0, 4.0],
        [5.0, -1.0, 4.0],
        [5.0, 1.0, 4.0],
        [5.0, 3.0, 4.0],
    ];
    create_cv_curve(world, "FreeCurve1", &end);
    begin(world, ALIGN);
    set_open_choice(world, "Rows to Modify", "Project");
}

#[when("I select a free curve end and then a surface")]
fn when_select_free_curve_end_then_surface(world: &mut BddWorld) {
    pick_at(world, PICKS, [5.0, 3.0, 4.0]);
    pick_at(world, PICKS, MIDDLES[0]);
    accept(world);
}

#[then("a curve-on-surface is created by projection and the curve aligns to it")]
fn then_cos_created_and_curve_aligned(world: &mut BddWorld) {
    let curve = made(world);
    let samples = edge_samples(world, &curve, 0, 101);
    let (body, face) = side_face(world, 0);
    let gap_at = |end| distance(nearest_on_face(world, &body, &face, end).0, end);
    let gap = gap_at(samples[0]).min(gap_at(samples[100]));
    assert!(gap < SAME_CV_CM, "the nearest end is {gap} cm from P1");
    assert_accessible_text_contains(world, "Curve on Surface1");
}

#[given("an align preview at G2 between P2 and P1")]
fn given_align_preview_g2(world: &mut BddWorld) {
    preview_two_patches(world, "G2");
}

#[when("I set Continuity to G3 Curvature")]
fn when_set_continuity_g3(world: &mut BddWorld) {
    set_open_choice(world, "Continuity", "G3");
    accept(world);
}

/// The largest difference in percent of the curvature rates with G3.
const SAME_RATE: f64 = 10.0;

/// The geometry can show equal curvature. Its rate comes from the edit panel of the alignment.
#[then("the continuity evaluation reports matching curvature rate across the edge")]
fn then_continuity_reports_matching_g3(world: &mut BddWorld) {
    let aligned = made(world);
    assert_curvature_with_others(world, &aligned, 1);
    edit_panel::open(world, &aligned);
    reveal(world, "Reached Continuity");
    expect::field_value(world, "Reached Continuity", "G3");
    reveal(world, "Curvature Rate");
    let rate = expect::number_in_field(world, "Curvature Rate");
    assert!(rate <= SAME_RATE, "the curvature rates differ by {rate} %");
    edit_panel::close_with(world, "Cancel");
}

#[given("a trimmed surface edge")]
fn given_trimmed_surface_edge(world: &mut BddWorld) {
    given_surface_trimmed_twice(world);
    add_facing(world, "FixedSrf", 12.0, true);
}

/// The two trims leave the part from x = 2 cm to x = 8 cm. The panel takes the surface
/// to modify first, and its side at the lowest U is the edge to modify.
#[when("I pick it as the edge to modify")]
fn when_pick_trimmed_edge_to_modify(world: &mut BddWorld) {
    begin(world, ALIGN);
    pick_at(world, PICKS, [5.0, 5.0, 0.0]);
    pick_at(world, PICKS, [14.5, 2.5, 0.0]);
    expect::field_value(world, PICKS, "2/2");
}

#[then(regex = r#"^the pick is refused with the prompt "([^"]+)"$"#)]
fn then_pick_refused_with_prompt(world: &mut BddWorld, expected_prompt: String) {
    assert_accessible_text_contains(world, &expected_prompt);
    assert_nothing_made(world);
}

/// Two flat patches with a gap from x = 9.9 to x = 10.1 cm.
#[given("two surfaces 2 mm apart at their shared boundary")]
fn given_two_surfaces_2mm_apart(world: &mut BddWorld) {
    for (name, start) in [("GapPatch1", 0.9), ("GapPatch2", 10.1)] {
        let steps = [0.0, 3.0, 6.0, 9.0];
        let rows = steps.map(|y| steps.map(|x| [start + x, y, 0.0]));
        add_named_feature(world, "networkSurface", json!({ "uCurves": rows }), name);
    }
    keep_sides(world);
}

#[when("I align G0 with Position Influence 1.0")]
fn when_align_g0_position_influence_1(world: &mut BddWorld) {
    begin(world, ALIGN);
    set_open_choice(world, "Continuity", "G0");
    pick_sides(world);
    reveal(world, "Position Influence");
    fill_field(world, "Position Influence", "1.0");
    accept(world);
}

/// "About" is a tenth of the distance.
#[then("both boundaries move about 1 mm to meet")]
fn then_both_boundaries_move_about_1mm(world: &mut BddWorld) {
    for side in [0, 1] {
        let moved = side_motion(world, side);
        let most = moved.iter().map(|by| by[0].abs()).fold(0.0, f64::max);
        assert!((most - 0.1).abs() < 0.01, "side {side}: moved {most} cm");
    }
}

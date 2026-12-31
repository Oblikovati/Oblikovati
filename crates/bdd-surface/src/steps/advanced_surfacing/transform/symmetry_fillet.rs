// SPDX-License-Identifier: GPL-2.0-only
//! Symmetry and fillet transform steps (#4304).

use super::known_patch::{cvs, middle, shaped_patch};
use crate::{
    steps::{
        advanced_surfacing::{
            edit_panel::set_open_choice,
            geometry_probe::{Point3, SAME_POINT_CM, distance, edge_samples, feature_body, minus},
            joints::assert_tangent_to_others,
            ops::fillet::create_perpendicular_fillet_sets,
            shared::{assert_live_ui_text, click_ui_widget, create_cv_curve},
            tool_picks::{accept, made, pick_at, pick_edge_near, pick_face_near},
            tool_windows::open_tool,
        },
        expect,
        shell::open_pinned_in_live_window,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::SymmetrySetArgs;

const PLANE_ALIGN: &str = "Symmetry Plane Align";
const SYMMETRIC_FILLET: &str = "Symmetric Fillet";
const TWO_SETS: &str = "fixtures/cad/advanced-surfacing/two-sets-intersecting.opd";
const FREE_CURVE: [Point3; 4] = [
    [0.0, 0.0, 3.0],
    [3.0, 0.0, 3.0],
    [6.0, 0.0, 3.0],
    [9.0, 0.0, 3.0],
];
/// The first point of the curve on set A: u = 0.15 and v = 0.2 of a square of 10 cm.
const CURVE_PLACE: Point3 = [1.5, 2.0, 0.0];

#[given(
    regex = r#"^a disposable copy of the native fixture "([^"]+)" is open with symmetry on the XZ plane$"#
)]
fn given_fixture_open_with_xz_symmetry(world: &mut BddWorld, rel_path: String) {
    open_pinned_in_live_window(world, &rel_path);
    set_symmetry_plane(world);
}

fn set_symmetry_plane(world: &mut BddWorld) {
    world
        .client()
        .expect("wire client")
        .symmetry()
        .set(&SymmetrySetArgs {
            enabled: true,
            work_plane_ref: "xz".into(),
            target_body_keys: None,
            collection_id: String::new(),
            centerline_continuity: "g1".into(),
            show_zebra: false,
        })
        .expect("symmetry.set(xz)");
}

#[given(
    regex = r#"^a disposable copy of the native fixture "([^"]+)" with a curve-on-surface on set A is open$"#
)]
fn given_fixture_with_cos_on_set_a(world: &mut BddWorld, rel_path: String) {
    open_pinned_in_live_window(world, &rel_path);
}

#[given(regex = r#"^(Symmetry Plane Align|Symmetric Fillet) is active$"#)]
fn given_symmetry_tool_is_active(world: &mut BddWorld, tool: String) {
    open_tool(world, &tool);
}

/// A quarter of a hood that stops `gap_mm` before the plane y = 0 and is not square to it.
#[given(regex = r#"^the surface edge stops (\d+(?:\.\d+)?) mm short of the symmetry plane$"#)]
fn given_surface_edge_short_of_plane(world: &mut BddWorld, gap_mm: f64) {
    shaped_patch(world, 4, |x, y| {
        let away = 2.0 * f64::from(y);
        [2.0 * f64::from(x), gap_mm / 10.0 + away, 0.3 * away]
    });
    set_symmetry_plane(world);
}

#[given("Project For Position is off")]
fn given_project_for_position_off(world: &mut BddWorld) {
    open_tool(world, PLANE_ALIGN);
    expect::widget_checked(world, &["Project For Position"], false);
}

/// The scenario tells no action, thus this step does the complete alignment.
#[given("I pick a whole surface near the symmetry plane")]
fn given_whole_surface_near_plane(world: &mut BddWorld) {
    given_surface_edge_short_of_plane(world, 0.5);
    open_tool(world, PLANE_ALIGN);
    when_apply_symmetry_plane_align(world);
}

#[when("I select the half-hood surface")]
#[when("I apply Symmetry Plane Align")]
fn when_apply_symmetry_plane_align(world: &mut BddWorld) {
    let at = middle(world);
    pick_at(world, "Surface", at);
    accept(world);
}

/// The two CVs nearest to the plane in each line across it, nearest first.
fn pairs_at_plane(world: &BddWorld) -> Vec<[Point3; 2]> {
    let (cvs, width) = cvs(world);
    let is_across = (cvs[0][1] - cvs[1][1]).abs() > (cvs[0][0] - cvs[1][0]).abs();
    let count = cvs.len() / width;
    let lines: Vec<Vec<Point3>> = match is_across {
        true => cvs.chunks(width).map(<[Point3]>::to_vec).collect(),
        false => (0..width)
            .map(|v| (0..count).map(|u| cvs[u * width + v]).collect())
            .collect(),
    };
    let nearest = |mut line: Vec<Point3>| {
        line.sort_by(|a, b| a[1].abs().total_cmp(&b[1].abs()));
        [line[0], line[1]]
    };
    lines.into_iter().map(nearest).collect()
}

/// A surface is tangent to its mirrored half when it is square to the plane.
fn assert_square_to_plane(world: &BddWorld, gap_cm: f64) {
    for [edge, next] in pairs_at_plane(world) {
        let step = minus(next, edge);
        assert!(
            (edge[1].abs() - gap_cm).abs() < 1e-6,
            "edge CV at {edge:?} cm"
        );
        let slope = step[0].hypot(step[2]) / step[1].abs();
        assert!(
            slope < 1e-6,
            "the surface leaves the plane with the slope {slope}"
        );
    }
}

#[then("its centre-line edge is tangent continuous with its mirrored half")]
#[then("its boundary nearest the plane is aligned")]
fn then_tangent_with_mirrored_half(world: &mut BddWorld) {
    assert_square_to_plane(world, 0.0);
}

#[then(
    regex = r#"^the tangent is corrected but the edge remains (\d+(?:\.\d+)?) mm from the plane$"#
)]
fn then_tangent_corrected_edge_remains(world: &mut BddWorld, gap_mm: f64) {
    assert_square_to_plane(world, gap_mm / 10.0);
}

#[given("Symmetric Fillet is waiting for set A")]
fn given_symmetric_fillet_waits(world: &mut BddWorld) {
    create_cv_curve(world, "FreeCurve", &FREE_CURVE);
    open_tool(world, SYMMETRIC_FILLET);
}

/// Two squares of 10 cm, on z = 0 and on y = 0. Both have the edge along X.
#[given("two surfaces that meet at an edge")]
fn given_surfaces_that_meet(world: &mut BddWorld) {
    create_perpendicular_fillet_sets(world);
}

/// The tool can refuse the edge, thus this step does not expect that the panel closes.
#[when(
    "I select that shared edge of the first surface as the contact line and then the second surface"
)]
fn when_select_shared_edge(world: &mut BddWorld) {
    pick_edge_near(world, "Set A", [5.0, 0.0, 0.0]);
    pick_face_near(world, "Set B", [5.0, 0.0, 5.0]);
    click_ui_widget(world, "OK");
}

#[given("a symmetric fillet preview with Section Type G2 Curvature")]
fn given_symmetric_fillet_preview(world: &mut BddWorld) {
    open_pinned_in_live_window(world, TWO_SETS);
    open_tool(world, SYMMETRIC_FILLET);
    set_open_choice(world, "Section Type", "G2 Curvature");
}

/// Set A is the plane z = 0 with the curve, and set B is the plane x = 8 cm.
#[when("I select the curve-on-surface and then set B")]
fn when_select_cos_and_set_b(world: &mut BddWorld) {
    pick_at(world, "Set A", CURVE_PLACE);
    pick_at(world, "Set B", [8.0, 5.0, 0.0]);
    accept(world);
}

#[when("I set Curvature to Side 1")]
fn when_set_curvature_side_1(world: &mut BddWorld) {
    set_open_choice(world, "Curvature", "Side 1");
}

#[when("I pick a free 3D curve")]
fn when_pick_free_3d_curve(world: &mut BddWorld) {
    pick_at(world, "Set A", FREE_CURVE[1]);
}

#[then("a fillet starts exactly on the curve-on-surface and meets set B tangentially")]
fn then_fillet_starts_on_curve(world: &mut BddWorld) {
    let fillet = made(world);
    assert_tangent_to_others(world, &fillet, 1);
    let count = feature_body(world, &fillet)
        .edge_keys
        .map_or(0, |keys| keys.len());
    let on_edges = (0..count).flat_map(|edge| edge_samples(world, &fillet, edge, 101));
    let gap = on_edges
        .map(|at| distance(at, CURVE_PLACE))
        .fold(f64::INFINITY, f64::min);
    assert!(
        gap < SAME_POINT_CM,
        "the fillet starts {gap} cm from the end of the curve"
    );
}

#[then("side 1 reports curvature continuity and side 2 reports tangent continuity")]
fn then_sides_report_continuity(world: &mut BddWorld) {
    expect::text_shown(world, &["Side 1: G2", "Side 2: G1"]);
}

#[then("the pick is refused")]
fn then_pick_refused(world: &mut BddWorld) {
    expect::field_value(world, "Set A", "0 (min 1)");
    assert_live_ui_text(world, "refused");
}

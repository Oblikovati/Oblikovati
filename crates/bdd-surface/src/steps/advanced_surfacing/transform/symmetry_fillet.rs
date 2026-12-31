// SPDX-License-Identifier: GPL-2.0-only
//! Symmetry and fillet transform steps (#4304).

use super::known_patch::{cvs, middle, shaped_patch};
use crate::{
    steps::{
        advanced_surfacing::{
            assertions::live_bodies,
            edit_panel::set_open_choice,
            geometry_probe::{
                Point3, SAME_POINT_CM, distance, edge_samples, feature_body, minus, nearest_on_edge,
            },
            joints::assert_tangent_to_others,
            ops::fillet::create_perpendicular_fillet_sets,
            shared::{assert_live_ui_text, click_ui_widget, create_cv_curve},
            tool_picks::{accept, begin, made, pick_at, pick_edge_near, pick_from_corner},
            tool_windows::{fill_field, open_tool},
        },
        expect,
        part::panel_scroll::{reveal, scroll_to},
        shell::open_pinned_in_live_window,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::SymmetrySetArgs;

pub(super) const PLANE_ALIGN: &str = "Symmetry Plane Align";
const PROJECT: &str = "Project For Position";
const SYMMETRIC_FILLET: &str = "Symmetric Fillet";
const TWO_SETS: &str = "fixtures/cad/advanced-surfacing/two-sets-intersecting.opd";
const FLOW: &str = "Flow Control Interior";
const RANGE: [(&str, &str); 2] = [("Range Start", "0.2"), ("Range End", "0.8")];
const FREE_CURVE: [Point3; 4] = [
    [0.0, 0.0, 3.0],
    [3.0, 0.0, 3.0],
    [6.0, 0.0, 3.0],
    [9.0, 0.0, 3.0],
];
/// A place near the middle of the curve on set A, which is the square z = 0 of 10 cm.
const NEAR_CURVE: Point3 = [5.3, 4.8, 0.0];
/// Set B is the plane x = 8 cm. This place is on its half above set A.
const ON_SET_B: Point3 = [8.0, 5.0, 2.0];

#[given(
    regex = r#"^a disposable copy of the native fixture "([^"]+)" is open with symmetry on the XZ plane$"#
)]
fn given_fixture_open_with_xz_symmetry(world: &mut BddWorld, rel_path: String) {
    open_pinned_in_live_window(world, &rel_path);
    set_symmetry_plane(world);
}

/// Set the plane y = 0 as the symmetry plane of the part.
pub(super) fn set_symmetry_plane(world: &mut BddWorld) {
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
    begin(world, &tool);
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
    reveal(world, PROJECT);
    expect::widget_checked(world, &[PROJECT], true);
    click_ui_widget(world, PROJECT);
    expect::widget_checked(world, &[PROJECT], false);
}

/// Align the surface of the scenario, and leave its edge where it is.
///
/// # Example
/// `align_without_projection(world);`
pub(crate) fn align_without_projection(world: &mut BddWorld) {
    given_project_for_position_off(world);
    when_apply_symmetry_plane_align(world);
}

/// The open edit panel has the value that the user set.
///
/// # Example
/// `assert_projection_off(world);`
pub(crate) fn assert_projection_off(world: &mut BddWorld) {
    reveal(world, PROJECT);
    expect::widget_checked(world, &[PROJECT], false);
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
///
/// # Example
/// `assert_square_to_plane(world, 0.1);`
pub(crate) fn assert_square_to_plane(world: &BddWorld, gap_cm: f64) {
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
    begin(world, SYMMETRIC_FILLET);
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
    pick_from_corner(world, "Set B", [5.0, 0.0, 5.0]);
    click_ui_widget(world, "OK");
}

#[given("a symmetric fillet preview with Section Type G2 Curvature")]
fn given_symmetric_fillet_preview(world: &mut BddWorld) {
    open_pinned_in_live_window(world, TWO_SETS);
    begin(world, SYMMETRIC_FILLET);
    pick_curve_and_set_b(world);
    set_open_choice(world, "Section Type", "G2 Curvature");
}

fn pick_curve_and_set_b(world: &mut BddWorld) {
    pick_edge_near(world, "Set A", NEAR_CURVE);
    pick_from_corner(world, "Set B", ON_SET_B);
}

#[when("I select the curve-on-surface and then set B")]
fn when_select_cos_and_set_b(world: &mut BddWorld) {
    pick_curve_and_set_b(world);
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

/// The feature that has the curve on set A, and the number of the curve in its edges.
fn curve_on_set_a(world: &BddWorld) -> (String, usize) {
    let features = live_bodies(world).into_iter().flat_map(|body| {
        let count = body.edge_keys.map_or(0, |keys| keys.len());
        (0..count).map(move |edge| (body.feature_name.clone(), edge))
    });
    let gap = |(name, edge): &(String, usize)| {
        let inner = edge_samples(world, name, *edge, 9)
            .into_iter()
            .skip(1)
            .take(7);
        let gaps = inner.map(|at| distance(at, NEAR_CURVE));
        gaps.fold(f64::INFINITY, f64::min)
    };
    let edges = features.map(|edge| (gap(&edge), edge));
    let nearest = edges.min_by(|a, b| a.0.total_cmp(&b.0));
    nearest.expect("a curve on set A").1
}

/// One complete edge of the fillet is on the curve, and the fillet is tangent to both sets.
#[then("a fillet starts exactly on the curve-on-surface and meets set B tangentially")]
fn then_fillet_starts_on_curve(world: &mut BddWorld) {
    let fillet = made(world);
    let edges = feature_body(world, &fillet).edge_keys;
    let (curve, number) = curve_on_set_a(world);
    let gap = |edge| {
        let points = edge_samples(world, &fillet, edge, 101);
        let nearest = nearest_on_edge(world, &curve, number, &points);
        nearest.distances.into_iter().fold(0.0, f64::max)
    };
    let gaps: Vec<f64> = (0..edges.map_or(0, |keys| keys.len())).map(gap).collect();
    let on_curve = gaps.iter().filter(|gap| **gap < SAME_POINT_CM).count();
    assert_eq!(on_curve, 1, "edges on the curve; distances in cm: {gaps:?}");
    assert_tangent_to_others(world, &fillet, 2);
}

#[then("side 1 reports curvature continuity and side 2 reports tangent continuity")]
fn then_sides_report_continuity(world: &mut BddWorld) {
    let sides = ["Side 1: G2", "Side 2: G1"];
    // The result is below the fields, which are higher than the panel. It is a text and not a
    // control, thus the wheel goes to the end of the panel.
    scroll_to(world, sides[1], -2);
    expect::text_shown(world, &sides);
}

#[then("the pick is refused")]
fn then_pick_refused(world: &mut BddWorld) {
    expect::field_value(world, "Set A", "0 (min 1)");
    assert_live_ui_text(world, "refused");
}

#[then("the prompt line explains that the contact line must lie inside the first surface set")]
fn then_prompt_explains_contact_line(world: &mut BddWorld) {
    expect::status(
        world,
        &["contact line must lie inside the first surface set"],
    );
}

#[given(
    "an accepted symmetric fillet with Flip Fillet on, Flow Control Interior Edge align, Modify range 0.2 to 0.8 and Chain Select on"
)]
fn given_flipped_symmetric_fillet(world: &mut BddWorld) {
    open_pinned_in_live_window(world, TWO_SETS);
    begin(world, SYMMETRIC_FILLET);
    pick_curve_and_set_b(world);
    for field in ["Flip Fillet", "Modify Range", "Chain Select"] {
        reveal(world, field);
        click_ui_widget(world, field);
        expect::widget_checked(world, &[field], true);
    }
    for (field, value) in RANGE {
        reveal(world, field);
        fill_field(world, field, value);
    }
    reveal(world, FLOW);
    set_open_choice(world, FLOW, "Edge align");
    accept(world);
}

#[then(
    "Flip Fillet, Flow Control, the Modify range fractions and Chain Select show the values I set"
)]
fn then_symmetric_fillet_options_are_kept(world: &mut BddWorld) {
    for field in ["Flip Fillet", "Modify Range", "Chain Select"] {
        reveal(world, field);
        expect::widget_checked(world, &[field], true);
    }
    for (field, value) in RANGE {
        reveal(world, field);
        expect::field_value(world, field, value);
    }
    reveal(world, FLOW);
    expect::field_value(world, FLOW, "Edge align");
}

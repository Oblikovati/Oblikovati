// SPDX-License-Identifier: GPL-2.0-only
//! Ball corner, bridge fillet, and corner blend. The application has none of the three commands
//! (#4304, review of #4453).

use crate::{
    steps::{
        advanced_surfacing::{
            assertions::live_bodies,
            audit::{
                collections::{add_flat_patch, add_level_patch},
                notes::{recall, remember},
            },
            domain_checks::create_keypoint_line,
            edit_panel::set_open_choice,
            geometry_probe::{Point3, edge_key, face_key},
            joints::{assert_curvature_with_others, assert_tangent_to_others},
            nav_pick::view_pick::{click_shown, drag_places, picked_refs},
            shared::{add_named_feature, click_ui_widget, list_model_features},
            surfaces_ext::faces::{assert_edge_shape, edges_of, face_count},
            tool_picks::{
                accept, assert_nothing_made, assert_value_refused, begin, edge_near, made,
                pick_face_near,
            },
            tool_windows::fill_field,
        },
        expect,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use serde_json::json;
use std::f64::consts::TAU;

const BALL_CORNER: &str = "Ball Corner";
const BRIDGE_FILLET: &str = "Bridge Fillet";
const CORNER_BLEND: &str = "Corner Blend";
/// The middle of the base surface of the corner, away from the fillets.
const BASE: Point3 = [5.0, 5.0, 0.0];

/// The middle of fillet `index` of `count` fillets around the corner, as in the fixtures.
fn fillet_place(index: usize, count: usize) -> Point3 {
    let angle = index as f64 / count as f64 * TAU;
    [5.15 + angle.cos(), 5.0 + angle.sin(), 2.0]
}

/// `count` walls that meet above a flat base. The walls stand `away` cm from their place.
fn add_corner(world: &mut BddWorld, count: usize, away: f64) {
    add_flat_patch(world, "CornerBase", [0.0, 10.0], [0.0, 10.0]);
    for index in 0..count {
        let angle = index as f64 / count as f64 * TAU;
        let shift = away * index as f64;
        let row = |height: f64| {
            [0.0, 1.0, 2.0].map(|reach| {
                [
                    5.0 + shift + reach * angle.cos(),
                    5.0 + reach * angle.sin(),
                    height,
                ]
            })
        };
        let args = json!({ "uCurves": [row(0.5), row(2.0), row(3.5)] });
        add_named_feature(world, "networkSurface", args, &format!("Fillet{index}"));
    }
}

fn pick_fillets(world: &mut BddWorld, count: usize) {
    for index in 0..count {
        pick_face_near(world, "Fillets", fillet_place(index, count));
    }
}

#[given("Ball Corner is active")]
fn given_ball_corner_active(world: &mut BddWorld) {
    begin(world, BALL_CORNER);
}

#[when("I select the three fillets and the primary surface")]
fn when_select_three_fillets_primary(world: &mut BddWorld) {
    pick_fillets(world, 3);
    pick_face_near(world, "Primary Surface", BASE);
    accept(world);
}

#[then("a ball-type corner patch is created with tangent continuity by default")]
fn then_ball_corner_created(world: &mut BddWorld) {
    assert_tangent_to_others(world, &made(world), 4);
}

#[given("a ball corner preview")]
fn given_ball_corner_preview(world: &mut BddWorld) {
    add_corner(world, 3, 0.0);
    begin(world, BALL_CORNER);
    pick_fillets(world, 3);
    pick_face_near(world, "Primary Surface", BASE);
}

#[when("I clear Build Surface")]
fn when_clear_build_surface(world: &mut BddWorld) {
    click_ui_widget(world, "Build Surface");
    expect::widget_checked(world, &["Build Surface"], false);
    accept(world);
}

/// The base had four edges. The hole gives it more, and no surface may close the hole.
#[then("the corner surface is removed and only the trimmed hole remains")]
fn then_only_trimmed_hole(world: &mut BddWorld) {
    let hole = made(world);
    assert_eq!(
        face_count(world, &hole),
        1,
        "surfaces: the trimmed base only"
    );
    let count = edges_of(world, &hole).len();
    assert!(
        count > 4,
        "expected the edges of a hole in the base, got {count} edges"
    );
}

#[given("two of the three fillets do not intersect")]
fn given_non_meeting_fillets(world: &mut BddWorld) {
    add_corner(world, 3, 4.0);
}

#[when("I build the ball corner")]
fn when_build_ball_corner(world: &mut BddWorld) {
    begin(world, BALL_CORNER);
    for index in 0..3 {
        let [x, y, z] = fillet_place(index, 3);
        pick_face_near(world, "Fillets", [x + 4.0 * index as f64, y, z]);
    }
    pick_face_near(world, "Primary Surface", BASE);
    click_ui_widget(world, "OK");
}

#[then("it fails naming the non-meeting pair")]
fn then_ball_corner_fails_naming_pair(world: &mut BddWorld) {
    assert_nothing_made(world);
    expect::status(world, &["Fillet", "do not intersect"]);
}

#[given("Bridge Fillet is active")]
fn given_bridge_fillet_active(world: &mut BddWorld) {
    if live_bodies(world).is_empty() {
        add_bridge_with_far_side(world);
    }
    begin(world, BRIDGE_FILLET);
}

/// The scenario without a fixture is about a side A that is 10 cm away from the bridge.
fn add_bridge_with_far_side(world: &mut BddWorld) {
    for (name, x) in [("FarSideA", -20.0), ("BridgeSrf", 0.0), ("NearSideB", 10.0)] {
        add_flat_patch(world, name, [x, x + 10.0], [0.0, 10.0]);
    }
}

/// Middle of side A, of side B, and of the bridge between them, as in the fixture.
const BRIDGE_SETS: [(&str, Point3); 3] = [
    ("Side A", [0.0, 5.0, 5.0]),
    ("Side B", [20.0, 5.0, 5.0]),
    ("Bridge", [10.0, 5.0, 4.0]),
];

fn pick_bridge_sets(world: &mut BddWorld) {
    for (field, near) in BRIDGE_SETS {
        pick_face_near(world, field, near);
    }
}

#[when("I select side A, side B and then the bridge surface")]
fn when_select_bridge_three_sets(world: &mut BddWorld) {
    pick_bridge_sets(world);
    // The panel closes when it is accepted, thus its fields are read here for the last step.
    expect::text_absent(world, &["Radius"]);
    accept(world);
}

#[then("a circular fillet tangent to all three is built")]
fn then_tri_tangent_fillet_built(world: &mut BddWorld) {
    assert_tangent_to_others(world, &made(world), 3);
}

#[then("no radius input is offered")]
fn then_no_radius_input(world: &mut BddWorld) {
    begin(world, BRIDGE_FILLET);
    expect::text_absent(world, &["Radius"]);
}

/// Two walls and a bridge, in the places that the fixture has.
#[given("a bridge fillet preview")]
#[given("a bridge fillet preview between Side A, Side B and Bridge")]
fn given_bridge_fillet_preview(world: &mut BddWorld) {
    for (name, x) in [("WallA", 0.0), ("WallB", 20.0)] {
        let row = |z: f64| [0.0, 5.0, 10.0].map(|y| [x, y, z]);
        let args = json!({ "uCurves": [row(0.0), row(5.0), row(10.0)] });
        add_named_feature(world, "networkSurface", args, name);
    }
    add_level_patch(world, "BridgeSrf", [[2.0, 18.0], [0.0, 10.0]], 4.0);
    begin(world, BRIDGE_FILLET);
    pick_bridge_sets(world);
}

#[when("I enable Bridge Curve and set Bridge Treatment to Template")]
fn when_enable_bridge_curve_template(world: &mut BddWorld) {
    click_ui_widget(world, "Bridge Curve");
    set_open_choice(world, "Bridge Treatment", "Template");
    accept(world);
}

#[then("a free curve lies along the fillet's contact line on the bridge")]
fn then_free_bridge_curve(world: &mut BddWorld) {
    let features = list_model_features(world);
    let curve = features.iter().find(|f| f.name.contains("Bridge Curve"));
    let curve = curve.unwrap_or_else(|| panic!("expected a bridge curve in {features:?}"));
    let points = edges_of(world, &curve.name).concat();
    let is_on_bridge = points.iter().all(|at| (at[2] - 4.0).abs() < 1e-3);
    assert!(is_on_bridge, "expected points at z = 4 cm, got {points:?}");
}

#[then("the bridge surface becomes non-selectable reference geometry")]
fn then_bridge_is_template(world: &mut BddWorld) {
    click_shown(world, "BridgeSrf");
    let refs = picked_refs(world).expect("picked items");
    assert!(
        refs.is_empty(),
        "expected no pick on the bridge, got {refs:?}"
    );
}

#[when("I select a side A surface that has no intersection with the bridge")]
fn when_select_disjoint_side_a(world: &mut BddWorld) {
    for (field, x) in [("Side A", -15.0), ("Side B", 15.0), ("Bridge", 5.0)] {
        pick_face_near(world, field, [x, 5.0, 0.0]);
    }
    click_ui_widget(world, "OK");
}

#[then("no fillet is built and the prompt explains the requirement")]
fn then_disjoint_bridge_rejected(world: &mut BddWorld) {
    assert_nothing_made(world);
    expect::status(world, &["intersect"]);
}

#[when("I turn Bezier in V on")]
fn when_bezier_in_v_on(world: &mut BddWorld) {
    click_ui_widget(world, "Bezier in V");
    accept(world);
}

#[then("the section is a degree-5 Bezier meeting all three sets with curvature continuity")]
fn then_bezier_v_deg5_g2(world: &mut BddWorld) {
    let fillet = made(world);
    assert_edge_shape(world, &fillet, 5, 1);
    assert_curvature_with_others(world, &fillet, 3);
}

#[given("Corner Blend is active with Continuity Type G2 Curvature")]
fn given_corner_blend_g2_active(world: &mut BddWorld) {
    begin(world, CORNER_BLEND);
    set_open_choice(world, "Continuity Type", "G2");
}

#[when("I select the three fillets and the base surface")]
fn when_select_three_fillets_base(world: &mut BddWorld) {
    pick_fillets(world, 3);
    pick_face_near(world, "Base Surface", BASE);
    accept(world);
}

#[then("a corner patch closes the corner with curvature continuity to all four boundaries")]
fn then_corner_patch_g2(world: &mut BddWorld) {
    assert_curvature_with_others(world, &made(world), 4);
}

/// The place on the base where the drag of the next step starts.
const SIDE_A_START: Point3 = [7.0, 5.0, 0.0];

#[given("a three-fillet corner blend preview with Base Curve Type Freeform")]
fn given_corner_blend_freeform_preview(world: &mut BddWorld) {
    add_corner(world, 3, 0.0);
    begin(world, CORNER_BLEND);
    pick_fillets(world, 3);
    pick_face_near(world, "Base Surface", BASE);
    set_open_choice(world, "Base Curve Type", "Freeform");
    let value = expect::number_in_field(world, "Side A Param");
    remember(world, "side-a-param", &[value]);
}

#[when("I drag the Side A parameter manipulator")]
fn when_drag_side_a_param(world: &mut BddWorld) {
    let [x, y, z] = SIDE_A_START;
    drag_places(world, SIDE_A_START, [x + 1.0, y, z]);
}

#[then("the fourth edge start point moves along the base and the patch updates")]
fn then_fourth_edge_moves(world: &mut BddWorld) {
    let before = recall(world, "side-a-param")[0];
    let after = expect::number_in_field(world, "Side A Param");
    assert_ne!(after, before, "Side A Param after the drag");
    accept(world);
    let edge = edge_near(world, SIDE_A_START);
    let ends = [edge[0], edge[8]];
    let has_moved = ends
        .iter()
        .any(|end| (end[0] - 8.0).abs() < 0.2 && end[2].abs() < 1e-3);
    assert!(
        has_moved,
        "expected an end near x = 8 cm on the base, got {ends:?}"
    );
}

/// Fillet 0 has a trimmed side: a line across it removes the part above z = 2.5 cm.
#[given("four fillets meet at a corner and one fillet's side edge is trimmed")]
fn given_four_fillets_one_trimmed(world: &mut BddWorld) {
    add_corner(world, 4, 0.0);
    let cut = [[4.0, 5.0, 2.0], [8.0, 5.0, 3.0]];
    create_keypoint_line(world, "SideCut", cut[0], cut[1]);
    let args = json!({
        "targetFaceKey": face_key(world, "Fillet0"),
        "toolRef": edge_key(world, "SideCut", 0),
        "trimMode": "keepInside"
    });
    add_named_feature(world, "trim", args, "TrimmedF1");
}

#[when("I attempt a four-surface corner blend")]
fn when_attempt_four_surface_corner(world: &mut BddWorld) {
    begin(world, CORNER_BLEND);
    pick_fillets(world, 4);
    click_ui_widget(world, "OK");
}

#[then("no blend is built and the prompt states that natural side edges are required")]
fn then_trimmed_corner_rejected(world: &mut BddWorld) {
    assert_nothing_made(world);
    expect::status(world, &["natural"]);
}

#[when(regex = r"^I enter Side A Param ([0-9.]+)$")]
fn when_enter_side_a_param(world: &mut BddWorld, value: String) {
    begin(world, CORNER_BLEND);
    fill_field(world, "Side A Param", &value);
}

#[then("the value is refused")]
fn then_value_refused(world: &mut BddWorld) {
    assert_value_refused(world, &["range"]);
}

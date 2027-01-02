// SPDX-License-Identifier: GPL-2.0-only
//! Trim and untrim of a flat patch by curves that lie on it. Each check reads the region that the
//! application draws (#4304, #4405).

use crate::{
    steps::advanced_surfacing::{
        audit::{
            collections::{add_flat_patch, body_box},
            drawn_panels::{click_place, look_down_at},
        },
        domain_checks::create_keypoint_line,
        edit_panel::show_field,
        geometry_probe::{Point3, edge_key, face_key, feature_body, feature_id, gaps, largest},
        shared::{add_named_feature, exec_cmd, list_model_features},
        visible_region::{Place, assert_drawn_at, drawn_triangles},
    },
    steps::expect,
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::FeatureRefArgs;
use serde_json::json;

/// The patch covers 0 to 10 cm along X and Y.
pub(super) const PATCH: &str = "TrimPatch1";
const CORNERS: [Place; 4] = [[0.3, 0.31], [9.7, 0.31], [9.7, 9.71], [0.3, 9.71]];
/// Places inside and outside the circle with a radius of 2 cm in the middle of the patch.
pub(crate) const IN_CIRCLE: [Place; 3] = [[5.0, 5.01], [5.0, 6.8], [3.3, 5.01]];
pub(crate) const OUT_OF_CIRCLE: [Place; 3] = [[5.0, 7.3], [2.7, 5.01], [7.3, 5.01]];
/// The first trim removes the part above X = 8 cm, and the second one the part below X = 2 cm.
const FIRST_TRIM: &str = "TrimStage1";
pub(crate) const SECOND_TRIM: &str = "TrimStage2";
const REMOVED_FIRST: Place = [9.0, 5.01];
const REMOVED_SECOND: Place = [1.0, 5.01];
const PIN_FIELD: &str = "Points in Regions to Keep";
const KEPT: Place = [5.0, 5.01];
/// Largest difference in cm between a trimmed side and its curve.
const SIDE_CM: f64 = 1e-3;

fn add_patch(world: &mut BddWorld) {
    add_flat_patch(world, PATCH, [0.0, 10.0], [0.0, 10.0]);
}

/// Trim the surface of the feature `surface` by the curve of the feature `curve`.
fn trim_by_curve(world: &mut BddWorld, surface: &str, curve: &str, mode: &str, name: &str) {
    let args = json!({
        "targetFaceKey": face_key(world, surface),
        "toolRef": edge_key(world, curve, 0),
        "trimMode": mode
    });
    add_named_feature(world, "trim", args, name);
}

fn untrim(world: &mut BddWorld, surface: &str, stages: &str, name: &str) {
    let args = json!({ "surface": face_key(world, surface), "stages": stages });
    add_named_feature(world, "untrim", args, name);
}

/// The surface of the feature `name` is the full patch with its four natural edges.
fn assert_full_patch(world: &BddWorld, name: &str) {
    assert_drawn_at(world, name, &[&CORNERS[..], &IN_CIRCLE].concat(), &[]);
    assert_eq!(feature_body(world, name).edges, 4, "edges of {name:?}");
    assert_reach(world, name, 0.0, 10.0);
}

/// The surface of the feature `name` goes from `low` to `high` along X.
fn assert_reach(world: &BddWorld, name: &str, low: f64, high: f64) {
    let read = body_box(world, name);
    let wanted = [[low, 0.0, 0.0], [high, 10.0, 0.0]];
    let gap = largest(&gaps(&read, &wanted));
    assert!(
        gap <= SIDE_CM,
        "{name:?}: expected {wanted:?} cm, got {read:?} cm"
    );
}

#[given("a patch with a closed curve-on-surface inside it")]
pub(super) fn given_patch_with_closed_cos(world: &mut BddWorld) {
    add_patch(world);
    let circle = json!({ "shape": "circle", "points": [[5.0, 5.0, 0.0]], "radius": "2 cm" });
    add_named_feature(world, "keypointCurve", circle, "TrimCircle");
}

#[when("I trim the patch, discarding the region inside the curve")]
fn when_trim_discarding_inside(world: &mut BddWorld) {
    trim_by_curve(world, PATCH, "TrimCircle", "keepOutside", "Trim1");
}

#[then("the patch shows a hole bounded by the curve")]
fn then_patch_shows_hole(world: &mut BddWorld) {
    let shown = [&CORNERS[..], &OUT_OF_CIRCLE].concat();
    assert_drawn_at(world, "Trim1", &shown, &IN_CIRCLE);
    assert_reach(world, "Trim1", 0.0, 10.0);
}

#[then("the hidden region can be recovered later")]
fn then_hidden_region_recoverable(world: &mut BddWorld) {
    untrim(world, "Trim1", "all", "UntrimRecovered1");
    assert_full_patch(world, "UntrimRecovered1");
}

#[given("a patch crossed by a curve-on-surface")]
fn given_patch_crossed_by_cos(world: &mut BddWorld) {
    add_patch(world);
    create_keypoint_line(world, "SplitLine", [4.0, -1.0, 0.0], [4.0, 11.0, 0.0]);
}

#[when("I split it along the curve")]
fn when_split_along_curve(world: &mut BddWorld) {
    trim_by_curve(world, PATCH, "SplitLine", "divide", "Split1");
}

#[then("two trimmed surfaces are created, one on each side of the curve")]
fn then_two_trimmed_surfaces_created(world: &mut BddWorld) {
    let faces = drawn_triangles(world, "Split1").into_iter();
    let mut reaches: Vec<[f64; 2]> = faces.map(|face| reach_along_x(&face.concat())).collect();
    reaches.sort_by(|a, b| a[0].total_cmp(&b[0]));
    let near = |a: f64, b: f64| (a - b).abs() <= SIDE_CM;
    let is_split = matches!(reaches[..], [[a, b], [c, d]]
        if near(a, 0.0) && near(b, 4.0) && near(c, 4.0) && near(d, 10.0));
    assert!(
        is_split,
        "expected 0 to 4 cm and 4 to 10 cm, got {reaches:?}"
    );
}

fn reach_along_x(corners: &[[f64; 3]]) -> [f64; 2] {
    let along = corners.iter().map(|corner| corner[0]);
    let start = [f64::INFINITY, f64::NEG_INFINITY];
    along.fold(start, |[low, high], x| [low.min(x), high.max(x)])
}

#[given("a curve-on-surface that does not reach the surface edge at one end")]
fn given_open_cos_not_reaching_edge(world: &mut BddWorld) {
    add_patch(world);
    create_keypoint_line(world, "OpenLine", [4.0, -1.0, 0.0], [4.0, 6.0, 0.0]);
}

#[when("I place a region pin")]
fn when_place_region_pin(world: &mut BddWorld) {
    exec_cmd(world, "Surface.Trim");
    expect::dialog_open(world, true);
    // The open panel covers the left part of the view, thus the patch must be in the right part.
    look_down_at(world, [-5.0, 5.0, 0.0]);
    pick_in_view(world, "Target Surface", [2.0, 3.0, 0.0]);
    pick_in_view(world, "Cutting Plane, Edge, or Curve", [4.0, -0.5, 0.0]);
    show_field(world, PIN_FIELD);
    press_field(world, PIN_FIELD);
    click_place(world, [7.0, 3.0, 0.0]);
    expect::field_value(world, PIN_FIELD, "1 (min 0)");
}

/// Make the selection `field` of the open panel active, and click `at` for its one item.
fn pick_in_view(world: &mut BddWorld, field: &str, at: Point3) {
    press_field(world, field);
    click_place(world, at);
    expect::field_value(world, field, "1/1");
}

fn press_field(world: &mut BddWorld, field: &str) {
    let pressed = world.click_widget_with_role(field, "button");
    pressed.unwrap_or_else(|e| panic!("press {field:?}: {e}"));
}

#[then("no trim is performed")]
fn then_no_trim_performed(world: &mut BddWorld) {
    let features = list_model_features(world);
    let names: Vec<&str> = features.iter().map(|f| f.name.as_str()).collect();
    assert_eq!(
        names,
        [PATCH, "OpenLine"],
        "features after the refused trim"
    );
    assert_full_patch(world, PATCH);
}

#[given("a patch trimmed with a hole")]
pub(crate) fn given_patch_trimmed_with_hole(world: &mut BddWorld) {
    given_patch_with_closed_cos(world);
    when_trim_discarding_inside(world);
    then_patch_shows_hole(world);
}

#[when("I untrim it")]
fn when_untrim_it(world: &mut BddWorld) {
    untrim(world, "Trim1", "all", "Untrim1");
}

#[then("the full untrimmed patch is restored")]
fn then_full_untrimmed_patch_restored(world: &mut BddWorld) {
    assert_full_patch(world, "Untrim1");
}

#[given("a patch trimmed once along a curve-on-surface")]
fn given_patch_trimmed_once(world: &mut BddWorld) {
    add_patch(world);
    create_keypoint_line(world, "FirstLine", [8.0, -1.0, 0.0], [8.0, 11.0, 0.0]);
    trim_by_curve(world, PATCH, "FirstLine", "keepInside", FIRST_TRIM);
    assert_first_result(world, FIRST_TRIM);
}

#[when("I trim it again along a second curve-on-surface")]
fn when_trim_again(world: &mut BddWorld) {
    create_keypoint_line(world, "SecondLine", [2.0, -1.0, 0.0], [2.0, 11.0, 0.0]);
    trim_by_curve(world, FIRST_TRIM, "SecondLine", "keepOutside", SECOND_TRIM);
    assert_drawn_at(
        world,
        SECOND_TRIM,
        &[KEPT],
        &[REMOVED_FIRST, REMOVED_SECOND],
    );
}

/// The first trim alone has an effect on the surface of the feature `name`.
fn assert_first_result(world: &BddWorld, name: &str) {
    assert_drawn_at(world, name, &[KEPT, REMOVED_SECOND], &[REMOVED_FIRST]);
    assert_reach(world, name, 0.0, 8.0);
}

/// A surface from X = 2 cm to X = 8 cm and from Y = 0 to Y = 10 cm, which two trims made.
#[given("a surface trimmed twice in sequence")]
#[given("a surface trimmed twice in sequence, which reports two trim stages")]
pub(crate) fn given_surface_trimmed_twice(world: &mut BddWorld) {
    given_patch_trimmed_once(world);
    when_trim_again(world);
}

/// The application gives no number of stages, thus each untrim must remove one of them.
#[then("the patch has two trim stages")]
fn then_patch_has_two_stages(world: &mut BddWorld) {
    when_untrim_with_stages_last(world);
    assert_first_result(world, "UntrimLast1");
    then_one_stage_is_left(world);
}

#[then("the result of the first stage is kept with the patch")]
fn then_first_result_is_kept(world: &mut BddWorld) {
    assert_first_result(world, "UntrimLast1");
}

#[when("I untrim with Untrim Stages Last")]
pub(crate) fn when_untrim_with_stages_last(world: &mut BddWorld) {
    untrim(world, SECOND_TRIM, "last", "UntrimLast1");
}

#[then("only the second trim is removed")]
#[then("its visible region is the result of the first trim")]
fn then_only_second_trim_removed(world: &mut BddWorld) {
    assert_first_result(world, "UntrimLast1");
}

/// One more untrim must give the full patch. It uses up the surface, thus it is deleted again.
#[then("the surface reports one trim stage")]
fn then_one_stage_is_left(world: &mut BddWorld) {
    untrim(world, "UntrimLast1", "last", "UntrimLast2");
    assert_full_patch(world, "UntrimLast2");
    let id = feature_id(world, "UntrimLast2");
    let client = world.client().expect("wire client");
    let deleted = client.features().delete(&FeatureRefArgs { id });
    deleted.unwrap_or_else(|e| panic!("delete UntrimLast2: {e}"));
}

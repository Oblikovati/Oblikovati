// SPDX-License-Identifier: GPL-2.0-only
//! Edit Feature and Edit CVs on a skin that follows sketches (#4405).

use crate::{
    steps::{
        advanced_surfacing::{
            assertions::live_bodies,
            audit::{
                collections::body_box,
                notes::{recall, remember},
            },
            edit_panel,
            geometry_probe::face_key,
            shared::{add_named_feature, create_cv_curve, ensure_part_doc, list_model_features},
            tool_picks::made,
            transform::sculpted_skin::{
                LENGTH_CM, LONGER_CM, add_line_sketch, add_sketched_skin, add_unsculpted,
                assert_one_cv_moved, lengthen_first_line, move_inner_cv,
            },
        },
        expect,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use serde_json::json;

const SKIN: &str = "Skin1";
const CURVE: &str = "Crv1";
const SCULPT: &str = "CV Sculpt1";
/// An offset of the skin, which follows each change of it.
const DEPENDENT: &str = "SkinOffset1";
const GAP_CM: f64 = 0.1;
const CROWNED: &str = "height of the crowned skin";
const SAME_CM: f64 = 1e-6; // tol:display

/// A skin between one line of each of two sketches: only a skin of two sections has a crown.
#[given(r#"a committed Skin feature "Skin1" and a committed 3D CV Curve "Crv1""#)]
fn given_crowned_skin_and_curve(world: &mut BddWorld) {
    ensure_part_doc(world);
    let sections = [0.0, 4.0].map(|y| {
        let [[sketch, line], _] = add_line_sketch(world, [y, y + 10.0]);
        json!({ "sketchIndex": sketch as i64, "entityId": line as u64 })
    });
    let args = json!({
        "uCurveRefs": sections, "crownMode": "proportional", "crownValue": "0.1"
    });
    add_named_feature(world, "networkSurface", args, SKIN);
    let cvs = [
        [0.0, 20.0, 0.0],
        [5.0, 22.0, 0.0],
        [10.0, 20.0, 0.0],
        [15.0, 23.0, 0.0],
    ];
    create_cv_curve(world, CURVE, &cvs);
    let offset = json!({ "surfaceKeys": [face_key(world, SKIN)], "distance": "1 mm" });
    add_named_feature(world, "surfaceOffset", offset, DEPENDENT);
}

/// Extent in cm along Z of the surface `name`.
fn depth(world: &BddWorld, name: &str) -> f64 {
    let [low, high] = body_box(world, name);
    high[2] - low[2]
}

#[when(
    r#"I double-click "Skin1" or choose Edit Feature from its context menu in the Model Browser"#
)]
fn when_edit_skin(world: &mut BddWorld) {
    let depths = [SKIN, DEPENDENT].map(|name| depth(world, name));
    assert!(depths.iter().all(|it| *it > 0.1), "crowned: {depths:?} cm");
    let count = list_model_features(world).len();
    remember(world, CROWNED, &[depths[0], depths[1], count as f64]);
    edit_panel::open(world, SKIN);
}

#[then(r#"the dockable Properties panel reopens seeded with "Skin1"'s stored section selections and Class-A options"#)]
fn then_panel_has_stored_values(world: &mut BddWorld) {
    expect::field_value(world, "U Curves", "2 (min 2)");
    expect::field_value(world, "Crown Mode", "Proportional");
    expect::field_value(world, "Crown Value", "0.1");
}

#[when("I change Crown Mode or Continuity and click OK")]
fn when_change_crown_mode(world: &mut BddWorld) {
    edit_panel::set_open_choice(world, "Crown Mode", "Off");
    edit_panel::close_with(world, "OK");
}

/// Without a crown the skin is flat, and its offset is flat at the same distance.
#[then(r#""Skin1" and its downstream dependent features recompute in place"#)]
fn then_skin_and_offset_follow(world: &mut BddWorld) {
    let [skin, offset] = [SKIN, DEPENDENT].map(|name| body_box(world, name));
    let flat = [skin, offset].map(|[low, high]| high[2] - low[2]);
    assert!(
        flat.iter().all(|it| it.abs() <= SAME_CM),
        "flat: {flat:?} cm"
    );
    let gap = (offset[0][2] - skin[0][2]).abs();
    assert!((gap - GAP_CM).abs() <= SAME_CM, "offset of {gap} cm");
    let count = list_model_features(world).len() as f64;
    assert_eq!(count, recall(world, CROWNED)[2], "number of features");
    expect::browser_rows(world, &[SKIN, CURVE, DEPENDENT], true);
}

#[given(r#"a Skin surface "Skin1" driven by parametric 2D sketches "Sketch1" and "Sketch2""#)]
fn given_skin_of_named_sketches(world: &mut BddWorld) {
    add_sketched_skin(world, SKIN);
    let sketches = world.client().expect("wire client").sketch().list();
    let sketches = sketches.expect("sketch.list").sketches.unwrap_or_default();
    let names: Vec<&str> = sketches.iter().map(|it| it.name.as_str()).collect();
    assert_eq!(names, ["Sketch1", "Sketch2"], "sketches below the skin");
}

#[when(r#"I select an interior CV on "Skin1" using Edit CVs and pull it 2.0 mm along the surface normal"#)]
fn when_pull_inner_cv(world: &mut BddWorld) {
    move_inner_cv(world);
}

#[then(r#"a parametric "CV Sculpt1" feature is recorded in the Model Browser superseding "Skin1"'s body"#)]
fn then_sculpt_replaces_body(world: &mut BddWorld) {
    assert_eq!(made(world), SCULPT, "name of the new feature");
    expect::browser_rows(world, &[SKIN, SCULPT], true);
    let owners: Vec<String> = live_bodies(world)
        .into_iter()
        .map(|it| it.feature_name)
        .collect();
    assert_eq!(owners, [SCULPT], "features with a body");
    add_unsculpted(world);
    assert_one_cv_moved(world, SKIN, LENGTH_CM);
}

#[when(r#"I edit a width dimension in "Sketch1""#)]
fn when_edit_width(world: &mut BddWorld) {
    lengthen_first_line(world);
}

#[then(r#""Skin1" regenerates from the updated sketch and "CV Sculpt1" reapplies the 2.0 mm normal offset without losing history"#)]
fn then_sculpt_stays_on_new_skin(world: &mut BddWorld) {
    assert_one_cv_moved(world, SKIN, LONGER_CM);
    expect::browser_rows(world, &[SKIN, SCULPT], true);
}

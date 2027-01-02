// SPDX-License-Identifier: GPL-2.0-only
//! A new name of a sketch or a feature does not break the features that use it (#4405).

use crate::{
    steps::{
        advanced_surfacing::{
            audit::collections::body_box,
            geometry_probe::{face_key, feature_id},
            ops::fillet::add_fillet_on,
            shared::{
                add_named_feature, click_ui_widget, create_cv_curve, ensure_part_doc,
                list_model_features,
            },
            tool_windows::enter,
            transform::sculpted_skin::{
                LENGTH_CM, LONGER_CM, add_line_sketch, lengthen_first_line,
            },
        },
        expect,
        shell::browser_tree::tree,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use serde_json::json;

const SKIN: &str = "Skin1";
const TRIM: &str = "Trim1";
const FILLET: &str = "SurfaceFillet1";
const DEPTH_CM: f64 = 6.0;

#[given(r#"a 2D sketch "Sketch1" and a 3D curve "Crv1" driving a Skin feature "Skin1""#)]
fn given_skin_of_sketch_and_curve(world: &mut BddWorld) {
    ensure_part_doc(world);
    let [[sketch, line], _] = add_line_sketch(world, [0.0, 20.0]);
    let part = LENGTH_CM / 3.0;
    let cvs = [0.0, 1.0, 2.0, 3.0].map(|step| [part * step, DEPTH_CM, 0.0]);
    create_cv_curve(world, "Crv1", &cvs);
    let args = json!({ "uCurveRefs": [
        { "sketchIndex": sketch as i64, "entityId": line as u64 },
        { "featureId": feature_id(world, "Crv1") }
    ] });
    add_named_feature(world, "networkSurface", args, SKIN);
}

/// The trim keeps the half with the line of the sketch. The fillet is between it and a wall.
#[given(r#"a Trim feature and a Surface Fillet feature referencing "Skin1""#)]
fn given_trim_and_fillet(world: &mut BddWorld) {
    let trim = json!({
        "targetFaceKey": face_key(world, SKIN),
        "origin": [0.0, DEPTH_CM / 2.0, 0.0], "normal": [0.0, -1.0, 0.0], "keepPositive": true
    });
    add_named_feature(world, "trim", trim, TRIM);
    let rows = [0.0, 1.5, 3.0].map(|z| [-1.0, 1.0, DEPTH_CM].map(|y| [0.0, y, z]));
    add_named_feature(world, "networkSurface", json!({ "uCurves": rows }), "Wall");
    let sets = (face_key(world, TRIM), face_key(world, "Wall"));
    let args = json!({
        "radius": "5 mm", "sectionMode": "circular", "continuity": "g1", "trimType": "auto", "flipNormalB": false
    });
    add_fillet_on(world, sets, args, FILLET);
    assert_reach(world, LENGTH_CM);
}

/// The trimmed skin goes along X to the end of the line of the sketch.
fn assert_reach(world: &BddWorld, wanted: f64) {
    let [_, high] = body_box(world, FILLET);
    assert!(
        (high[0] - wanted).abs() <= 1e-4,
        "expected {wanted} cm, got {high:?} cm"
    );
    for name in [TRIM, FILLET] {
        let features = list_model_features(world);
        let found = features.iter().find(|feature| feature.name == name);
        let health = found.map(|feature| feature.health.as_str());
        assert!(matches!(health, Some("" | "ok")), "{name}: {health:?}");
    }
}

/// A sketch has its name in the field Rename of its menu.
fn rename_sketch(world: &mut BddWorld, name: &str, new: &str) {
    tree::open_menu(world, name);
    enter(world, "Rename", new);
    expect::browser_rows(world, &[new], true);
    expect::browser_rows(world, &[name], false);
}

/// A feature has its name in the window Properties of its row.
fn rename_feature(world: &mut BddWorld, name: &str, new: &str) {
    tree::choose_in_menu(world, name, "Properties");
    enter(world, "Name", new);
    click_ui_widget(world, "OK");
    expect::browser_rows(world, &[new], true);
}

#[when(r#"I rename "Sketch1" to "NoseProfile" and "Skin1" to "HoodOuter" in the Model Browser"#)]
fn when_rename_sources(world: &mut BddWorld) {
    rename_feature(world, SKIN, "HoodOuter");
    rename_sketch(world, "Sketch1", "NoseProfile");
}

#[when(r#"I modify a dimension in "NoseProfile""#)]
fn when_edit_renamed_sketch(world: &mut BddWorld) {
    lengthen_first_line(world);
}

#[then(r#""HoodOuter", the Trim feature and the Surface Fillet feature recompute cleanly without broken references"#)]
fn then_dependents_follow(world: &mut BddWorld) {
    assert_reach(world, LONGER_CM);
    expect::browser_rows(world, &["HoodOuter", "NoseProfile", TRIM, FILLET], true);
}

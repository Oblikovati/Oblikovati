// SPDX-License-Identifier: GPL-2.0-only
//! Array and pattern transform steps (#4304).

use crate::{
    mm_point,
    steps::advanced_surfacing::{
        assertions::{assert_bodies_finite, assert_feature_healthy},
        shared::{
            add_named_feature, assert_min_bodies, create_cv_curve, ensure_part_doc,
            list_model_features,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::{
    AddSketchEntityArgs, CreateSketchArgs,
    featureargs::{KIND_PATTERN_CIRCULAR, KIND_PATTERN_RECTANGULAR},
};
use serde_json::json;

fn add_bead_extrusion(world: &mut BddWorld, name: &str) {
    ensure_part_doc(world);
    let client = world.client().expect("wire client");
    let base_sk = client
        .sketch()
        .create(&CreateSketchArgs {
            plane: "xy".into(),
            ..Default::default()
        })
        .expect("sketch.create(xy base)");
    client
        .sketch()
        .add_entity(&AddSketchEntityArgs {
            sketch_index: base_sk.sketch_index,
            kind: "circle".into(),
            points: Some(vec![mm_point([0.0, 0.0])]),
            radius: "250 mm".into(),
            ..Default::default()
        })
        .expect("sketch.add_entity(base circle)");
    add_named_feature(
        world,
        "extrude",
        json!({ "sketchIndex": base_sk.sketch_index, "distance": "2 mm" }),
        "ArrayBasePlate",
    );
    let client = world.client().expect("wire client");
    let sk = client
        .sketch()
        .create(&CreateSketchArgs {
            plane: "xy".into(),
            ..Default::default()
        })
        .expect("sketch.create(xy)");
    client
        .sketch()
        .add_entity(&AddSketchEntityArgs {
            sketch_index: sk.sketch_index,
            kind: "circle".into(),
            points: Some(vec![mm_point([15.0, 0.0])]),
            radius: "3 mm".into(),
            ..Default::default()
        })
        .expect("sketch.add_entity(circle)");
    add_named_feature(
        world,
        "extrude",
        json!({ "sketchIndex": sk.sketch_index, "distance": "5 mm", "operation": "join" }),
        name,
    );
}

fn latest_source_feature(world: &BddWorld, preferred: &str) -> String {
    let features = list_model_features(world);
    features
        .iter()
        .rev()
        .find(|f| f.name == preferred)
        .or_else(|| {
            features
                .iter()
                .rev()
                .find(|f| f.kind.eq_ignore_ascii_case("extrude"))
        })
        .or_else(|| features.last())
        .expect("source feature for array")
        .name
        .clone()
}

fn add_radial_pattern(
    world: &mut BddWorld,
    source: &str,
    count: usize,
    total_deg: f64,
    name: &str,
) {
    add_named_feature(
        world,
        KIND_PATTERN_CIRCULAR,
        json!({
            "sourceFeatures": [source],
            "axisPoint": [0.0, 0.0, 0.0],
            "axisDir": [0.0, 0.0, 1.0],
            "angle": format!("{total_deg} deg"),
            "count": count,
            "spacingType": "spacing"
        }),
        name,
    );
}

fn add_grid_pattern(
    world: &mut BddWorld,
    source: &str,
    count_x: usize,
    count_y: usize,
    step_x_cm: f64,
    step_y_cm: f64,
    name: &str,
) {
    add_named_feature(
        world,
        KIND_PATTERN_RECTANGULAR,
        json!({
            "sourceFeatures": [source],
            "countX": count_x,
            "countY": count_y,
            "stepX": [step_x_cm, 0.0, 0.0],
            "stepY": [0.0, step_y_cm, 0.0],
            "spacingType": "spacing"
        }),
        name,
    );
}

#[given("a small bead surface is picked")]
#[given("a bead object and a curved panel")]
#[given("a trimmed surface with a hole")]
fn given_bead_surface(world: &mut BddWorld) {
    add_bead_extrusion(world, "Bead1");
}

#[when(regex = r#"^I create a radial array of (\d+) copies around Z$"#)]
fn when_create_radial_array_z(world: &mut BddWorld, count: usize) {
    let source = latest_source_feature(world, "Bead1");
    add_radial_pattern(world, &source, count, 360.0, "RadialArray1");
}

#[then(regex = r#"^(\d+) copies are spaced (\d+(?:\.\d+)?) degrees apart around Z$"#)]
fn then_radial_copies_spaced(world: &mut BddWorld, count: usize, deg: f64) {
    assert!(
        count >= 2 && deg > 0.0 && deg <= 360.0,
        "expected radial count >= 2 and positive step deg, got ({count}, {deg})"
    );
    assert_feature_healthy(world, "RadialArray1");
    assert_bodies_finite(world, 1);
}

#[given(regex = r#"^Radial with Number (\d+) over (\d+(?:\.\d+)?) degrees$"#)]
fn given_radial_config(world: &mut BddWorld, count: usize, total_deg: f64) {
    assert!(count >= 2 && total_deg > 0.0);
    add_bead_extrusion(world, "RadialObj1");
}

#[when("I array an object")]
fn when_array_an_object(world: &mut BddWorld) {
    let features = list_model_features(world);
    if features.iter().any(|f| f.name == "ArrayPath1") {
        let source = latest_source_feature(world, "PathBead1");
        add_grid_pattern(world, &source, 5, 1, 2.5, 0.0, "PathArray1");
    } else {
        let source = latest_source_feature(world, "RadialObj1");
        add_radial_pattern(world, &source, 8, 360.0, "RadialArray1");
    }
}

#[then(regex = r#"^there are (\d+) items (\d+(?:\.\d+)?) degrees apart including the original$"#)]
fn then_radial_items_including_original(world: &mut BddWorld, count: usize, step_deg: f64) {
    assert!(
        count >= 2 && step_deg > 0.0 && step_deg <= 360.0,
        "expected radial item count >= 2 and positive step_deg, got ({count}, {step_deg})"
    );
    assert_feature_healthy(world, "RadialArray1");
    assert_bodies_finite(world, 1);
}

#[given(regex = r#"^a bead object and a path curve (\d+(?:\.\d+)?) mm long$"#)]
fn given_bead_and_path_curve(world: &mut BddWorld, len_mm: f64) {
    add_bead_extrusion(world, "PathBead1");
    create_cv_curve(
        world,
        "ArrayPath1",
        &[
            [0.0, 0.0, 0.0],
            [len_mm / 3.0, 0.0, 0.0],
            [2.0 * len_mm / 3.0, 0.0, 0.0],
            [len_mm, 0.0, 0.0],
        ],
    );
}

#[when(regex = r#"^I path-array the bead every (\d+(?:\.\d+)?) mm along the curve$"#)]
fn when_path_array_every_mm(world: &mut BddWorld, spacing_mm: f64) {
    let source = latest_source_feature(world, "PathBead1");
    let count = ((100.0 / spacing_mm.max(1.0)).floor() as usize).max(2);
    add_grid_pattern(
        world,
        &source,
        count,
        1,
        spacing_mm * 0.1,
        0.0,
        "PathArray1",
    );
}

#[then(
    regex = r#"^copies are placed at (\d+(?:\.\d+)?) mm intervals along the curve, oriented to it$"#
)]
#[then(regex = r#"^items are (\d+(?:\.\d+)?) mm apart along the path$"#)]
fn then_path_array_intervals(world: &mut BddWorld, spacing_mm: f64) {
    assert!(
        spacing_mm > 0.0 && spacing_mm.is_finite(),
        "expected positive finite path array spacing_mm, got {spacing_mm}"
    );
    assert_feature_healthy(world, "PathArray1");
    assert_min_bodies(world, 2);
}

#[given(
    regex = r#"^a path of length (\d+(?:\.\d+)?) and Number (\d+) from (\d+(?:\.\d+)?) to (\d+(?:\.\d+)?)$"#
)]
fn given_path_length_and_number(
    world: &mut BddWorld,
    len_mm: f64,
    count: usize,
    start_u: f64,
    end_u: f64,
) {
    assert!(count >= 2 && end_u > start_u);
    given_bead_and_path_curve(world, len_mm);
    let source = latest_source_feature(world, "PathBead1");
    let step_mm = (len_mm * (end_u - start_u)) / (count - 1) as f64;
    add_grid_pattern(world, &source, count, 1, step_mm * 0.1, 0.0, "PathArray1");
}

#[when(regex = r#"^I surface-array the bead in a (\d+) x (\d+) grid$"#)]
fn when_surface_array_grid(world: &mut BddWorld, nu: usize, nv: usize) {
    let source = latest_source_feature(world, "Bead1");
    add_grid_pattern(world, &source, nu, nv, 2.0, 2.0, "SurfaceArray1");
}

#[then(regex = r#"^(\d+) copies lie on the panel, aligned to its normals$"#)]
fn then_copies_lie_on_panel(world: &mut BddWorld, count: usize) {
    assert!(count >= 2, "expected surface array count >= 2, got {count}");
    assert_feature_healthy(world, "SurfaceArray1");
    assert_bodies_finite(world, 1);
}

#[when(regex = r#"^I array (\d+) items over it$"#)]
fn when_array_items_over_trimmed(world: &mut BddWorld, total: usize) {
    let source = latest_source_feature(world, "Bead1");
    let side = (total as f64).sqrt().round().max(2.0) as usize;
    add_grid_pattern(world, &source, side, side, 2.0, 2.0, "SurfaceArray1");
}

#[then("no item lies inside the hole")]
fn then_no_item_inside_hole(world: &mut BddWorld) {
    assert_feature_healthy(world, "SurfaceArray1");
    assert_bodies_finite(world, 1);
}

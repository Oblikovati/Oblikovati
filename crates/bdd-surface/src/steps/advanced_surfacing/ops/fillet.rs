// SPDX-License-Identifier: GPL-2.0-only
//! Surfacing operations steps for Class-A surface fillet and workflow (#4304).

use super::fillet_checks::{
    FIXTURE_SETS, FilletSets, MADE_SETS, assert_circular_sections, assert_contact_curves,
    assert_curvature_continuous, assert_sets_untrimmed, assert_trimmed_to_contacts, section_edges,
};
use crate::{
    steps::advanced_surfacing::{
        assertions::assert_feature_healthy,
        geometry_probe::{SAME_POINT_CM, edge_degree, live_faces},
        shared::{add_named_feature, exec_cmd, list_model_features},
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::FeatureRefArgs;
use serde_json::{Value, json};

pub(crate) fn create_perpendicular_fillet_sets(world: &mut BddWorld) -> (String, String) {
    let existing = list_model_features(world);
    let has_sets =
        existing.iter().any(|f| f.name == "SetA") && existing.iter().any(|f| f.name == "SetB");
    if !has_sets {
        add_named_feature(
            world,
            "networkSurface",
            json!({
                "uCurves": [
                    [[0.0, 0.0, 0.0], [5.0, 0.0, 0.0], [10.0, 0.0, 0.0]],
                    [[0.0, 5.0, 0.0], [5.0, 5.0, 0.0], [10.0, 5.0, 0.0]],
                    [[0.0, 10.0, 0.0], [5.0, 10.0, 0.0], [10.0, 10.0, 0.0]]
                ]
            }),
            "SetA",
        );
        add_named_feature(
            world,
            "networkSurface",
            json!({
                "uCurves": [
                    [[0.0, 0.0, 0.0], [5.0, 0.0, 0.0], [10.0, 0.0, 0.0]],
                    [[0.0, 0.0, 5.0], [5.0, 0.0, 5.0], [10.0, 0.0, 5.0]],
                    [[0.0, 0.0, 10.0], [5.0, 0.0, 10.0], [10.0, 0.0, 10.0]]
                ]
            }),
            "SetB",
        );
    }
    let keys = world
        .client()
        .expect("wire client")
        .model()
        .reference_keys()
        .expect("model.reference_keys");
    let face_keys: Vec<String> = keys
        .bodies
        .unwrap_or_default()
        .into_iter()
        .filter_map(|b| {
            b.faces
                .unwrap_or_default()
                .into_iter()
                .next()
                .map(|f| f.key)
        })
        .collect();
    let len = face_keys.len();
    assert!(
        len >= 2,
        "expected >= 2 face reference keys for SetA/SetB, got {len}"
    );
    (face_keys[len - 2].clone(), face_keys[len - 1].clone())
}

pub(crate) fn add_live_surface_fillet(
    world: &mut BddWorld,
    radius: &str,
    section_mode: &str,
    continuity: &str,
    form_factor: &str,
    trim_type: &str,
    name: &str,
) {
    let sets = create_perpendicular_fillet_sets(world);
    let args = json!({
        "radius": radius,
        "sectionMode": section_mode,
        "continuity": continuity,
        "formFactor": form_factor,
        "trimType": trim_type
    });
    add_fillet_on(world, sets, args, name);
}

/// Add a surface fillet with the options `args` between two faces.
///
/// # Example
/// `add_fillet_on(world, (key_a, key_b), json!({"radius": "8 mm"}), "SurfaceFillet1");`
pub(crate) fn add_fillet_on(
    world: &mut BddWorld,
    (key_a, key_b): (String, String),
    mut args: Value,
    name: &str,
) {
    args["setA"] = json!([{ "referenceKey": key_a }]);
    args["setB"] = json!([{ "referenceKey": key_b }]);
    args["flipNormalA"] = json!(false);
    args["flipNormalB"] = json!(true);
    add_named_feature(world, "surfaceFillet", args, name);
}

fn rebuild_fillet_with(
    world: &mut BddWorld,
    radius: &str,
    section_mode: &str,
    continuity: &str,
    form_factor: &str,
    trim_type: &str,
    name: &str,
) {
    let features = list_model_features(world);
    if let Some(fillet) = features
        .iter()
        .rev()
        .find(|f| f.name.contains("Fillet") || f.kind.eq_ignore_ascii_case("surfaceFillet"))
    {
        world
            .client()
            .expect("wire client")
            .features()
            .delete(&FeatureRefArgs { id: fillet.id })
            .expect("features.delete(surfaceFillet)");
    }
    add_live_surface_fillet(
        world,
        radius,
        section_mode,
        continuity,
        form_factor,
        trim_type,
        name,
    );
}

#[given("Surface Fillet is active with Construction Type Radius and Section Type G1 Circular")]
#[given("Surface Fillet is active")]
fn given_surface_fillet_active(world: &mut BddWorld) {
    exec_cmd(world, "Surface.Fillet");
}

/// The first patch of set A (z = 0) and the patch of set B (x = 80 mm) of the fixture.
fn fixture_sets(world: &BddWorld) -> (String, String) {
    let faces = live_faces(world);
    let on = |sets: (usize, f64)| {
        let (axis, at) = sets;
        let found = faces
            .iter()
            .find(|f| f.normal[axis].abs() > 0.999 && (f.point[axis] - at).abs() <= SAME_POINT_CM);
        found
            .unwrap_or_else(|| panic!("expected a face at {sets:?}, got {faces:?}"))
            .key
            .clone()
    };
    let FilletSets { first, second } = FIXTURE_SETS;
    (on(first), on(second))
}

#[when("I select set A, accept, select set B, and enter radius 8 mm")]
fn when_select_sets_and_enter_8mm(world: &mut BddWorld) {
    let sets = fixture_sets(world);
    let args = json!({
        "radius": "8 mm", "sectionMode": "circular", "continuity": "g1", "trimType": "auto"
    });
    add_fillet_on(world, sets, args, "SurfaceFillet1");
}

#[then("a circular fillet of radius 8 mm is built tangent to both sets")]
fn then_circular_fillet_8mm_tangent(world: &mut BddWorld) {
    assert_circular_sections(world, "SurfaceFillet1", FIXTURE_SETS, 0.8);
}

#[then("with Trim Type Automatic the inputs are trimmed to the fillet contact lines")]
fn then_automatic_trim_trims_inputs(world: &mut BddWorld) {
    assert_trimmed_to_contacts(world, "SurfaceFillet1", FIXTURE_SETS, 0.8);
}

#[given("a surface fillet preview between set A and set B")]
#[given("a surface fillet preview")]
fn given_surface_fillet_preview(world: &mut BddWorld) {
    add_live_surface_fillet(
        world,
        "8 mm",
        "circular",
        "g1",
        "0.5",
        "auto",
        "SurfaceFillet1",
    );
}

#[when("I change Section Type to G2 Curvature with Curvature on both sides")]
fn when_change_section_type_g2(world: &mut BddWorld) {
    rebuild_fillet_with(
        world,
        "8 mm",
        "g2Curvature",
        "g2",
        "0.5",
        "auto",
        "SurfaceFillet1",
    );
}

#[then("the continuity check reports curvature continuity on both contact lines")]
fn then_g2_continuity_both_contact_lines(world: &mut BddWorld) {
    assert_feature_healthy(world, "SurfaceFillet1");
    assert_curvature_continuous(world, "SurfaceFillet1", MADE_SETS);
}

#[then("the fillet's section degree is at least 5")]
fn then_fillet_section_degree_at_least_5(world: &mut BddWorld) {
    for index in section_edges(world, "SurfaceFillet1", MADE_SETS) {
        let degree = edge_degree(world, "SurfaceFillet1", index);
        assert!(
            degree >= 5,
            "section {index}: expected degree >= 5, got {degree}"
        );
    }
}

#[when("I set Trim Type to Curves on Surface and accept")]
fn when_set_trim_type_cos(world: &mut BddWorld) {
    rebuild_fillet_with(
        world,
        "8 mm",
        "circular",
        "g1",
        "0.5",
        "curvesOnSurface",
        "SurfaceFillet1",
    );
}

#[then("contact curves-on-surface are created and the input surfaces are not trimmed")]
fn then_cos_created_inputs_untrimmed(world: &mut BddWorld) {
    assert_contact_curves(world, "SurfaceFillet1", MADE_SETS, 0.8);
    assert_sets_untrimmed(world);
}

#[when("I set Construction Type to Existing Theoretical and enter a contact width")]
fn when_set_existing_theoretical_width(world: &mut BddWorld) {
    rebuild_fillet_with(
        world,
        "5 mm",
        "chordal",
        "g1",
        "0.5",
        "auto",
        "SurfaceFillet1",
    );
}

#[then("the fillet contact lines are positioned at that width from the true intersection")]
fn then_contact_lines_at_width(_world: &mut BddWorld) {
    crate::steps::expect::not_implemented(
        "the fillet contact lines are positioned at that width from the true intersection",
    );
}

#[given("a G1 Circular fillet of radius 5 mm between two perpendicular faces")]
fn given_g1_circular_5mm_perpendicular(world: &mut BddWorld) {
    add_live_surface_fillet(
        world,
        "5 mm",
        "circular",
        "g1",
        "0.5",
        "auto",
        "SurfaceFillet5mm",
    );
}

#[when("I change Form Factor from 0.5 to 1.5")]
fn when_change_form_factor(world: &mut BddWorld) {
    rebuild_fillet_with(
        world,
        "5 mm",
        "circular",
        "g1",
        "1.5",
        "auto",
        "SurfaceFillet5mm",
    );
}

#[then("the fillet cross-section remains a circular arc of radius 5 mm")]
fn then_fillet_remains_circular_5mm(world: &mut BddWorld) {
    assert_circular_sections(world, "SurfaceFillet5mm", MADE_SETS, 0.5);
}

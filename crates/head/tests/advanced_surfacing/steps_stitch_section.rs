// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step bindings for Scenarios 1 and 2 of
//! `advanced-surfacing/integration.feature` (Stitching parametric + Class-A surfaces).

use super::AdvancedSurfacingWorld;
use super::harness::{
    add_feature, add_nurbs_base_surface, assert_healthy, assert_stitched_shell_no_shared_free_edge,
    create_zero_offset_top_surface, hex_decode, nurbs_patch_def, thicken_inputs, wire_call,
};
use cucumber::{given, then, when};
use oblikovati_api::{json::EmptyObject, wire::*};
use oblikovati_automation::{PartUpdateAccess, prepare_thicken_offset_definition};
use oblikovati_model::{feature::thicken_offset::ThickenOutputMode, surfacing::NurbsCurve3D};
use serde_json::json;

// --- Scenario 1: Stitch existing parametric surface + Class-A surface ---

#[given("a surface body made by an existing tool, for example an extruded surface")]
fn given_existing_tool_surface(world: &mut AdvancedSurfacingWorld) {
    let doc_id = world.doc_id();
    create_zero_offset_top_surface(
        &mut world.files,
        &mut world.guids,
        &mut world.replay,
        &world.extrude,
        &mut world.registry,
        &mut world.factory,
        doc_id,
    );
    world.stitch_refs = vec!["OffsetSrf1".into()];
}

#[given("a surface body made by a Class-A surface tool that shares an edge with it")]
fn given_surfacing_body_sharing_edge(world: &mut AdvancedSurfacingWorld) {
    {
        let host = world.host();
        add_feature(
            &host,
            "skin",
            json!({
                "sections": [
                    NurbsCurve3D::line([10.0, 10.0, 2.0], [10.0, 0.0, 2.0]),
                    NurbsCurve3D::line([10.0, 10.0, 7.0], [10.0, 0.0, 7.0]),
                ]
            }),
        );
    }
    let doc_id = world.doc_id();
    world.replay.ensure_part(&mut world.files, doc_id).unwrap();
    let eval = world.replay.current_part(&world.files, doc_id).unwrap();
    world.stitch_input_surface_count = eval
        .ordered_body_outputs()
        .filter(|(_, b)| b.is_surface())
        .count();
    assert_eq!(world.stitch_input_surface_count, 2);
    world.stitch_refs.push("Skin1".into());
    world.stitch_shared_mid = [10.0, 5.0, 2.0];
}

#[when("I run Stitch and select both surface bodies")]
fn when_select_both_surfaces_for_stitch(world: &mut AdvancedSurfacingWorld) {
    assert_eq!(world.stitch_refs.len(), 2, "expected 2 surface bodies");
}

#[when("I set the maximum tolerance to 0.01 mm")]
fn when_set_stitch_tolerance(world: &mut AdvancedSurfacingWorld) {
    world.stitch_tolerance = "0.01 mm".into();
}

#[when("I click OK in Properties")]
fn when_click_ok_in_properties(world: &mut AdvancedSurfacingWorld) {
    let refs = world.stitch_refs.clone();
    let tol = world.stitch_tolerance.clone();
    let host = world.host();
    add_feature(
        &host,
        featureargs::KIND_STITCH,
        json!({
            "surfaceRefs": refs,
            "tolerance": tol,
            "maintainAsSurface": true
        }),
    );
    assert_healthy(&host);
}

#[then("the part contains one stitched surface feature in the browser")]
fn then_one_stitched_feature_in_browser(world: &mut AdvancedSurfacingWorld) {
    let names = world.browser_feature_names();
    let stitch_count = names.iter().filter(|n| n.starts_with("Stitch")).count();
    assert_eq!(
        stitch_count, 1,
        "expected 1 stitched surface feature in browser, saw {names:?}"
    );
}

#[then("the two input surface bodies are superseded by one stitched surface body")]
fn then_two_inputs_superseded_by_one_stitched(world: &mut AdvancedSurfacingWorld) {
    let doc_id = world.doc_id();
    world.replay.ensure_part(&mut world.files, doc_id).unwrap();
    let eval = world.replay.current_part(&world.files, doc_id).unwrap();
    let active_surfaces = eval
        .ordered_body_outputs()
        .filter(|(_, b)| b.is_surface())
        .count();
    assert_eq!(world.stitch_input_surface_count, 2);
    assert_eq!(
        active_surfaces, 1,
        "expected 2 input surface bodies superseded by 1 stitched surface body, got {active_surfaces}"
    );
}

#[then("the shared boundary has no free edge")]
fn then_shared_boundary_has_no_free_edge(world: &mut AdvancedSurfacingWorld) {
    let doc_id = world.doc_id();
    let shared_mid = world.stitch_shared_mid;
    assert_stitched_shell_no_shared_free_edge(
        &mut world.files,
        &mut world.replay,
        doc_id,
        shared_mid,
    );
}

#[then("the stitched result can be selected as a surface body by other commands")]
fn then_stitched_result_selectable_by_other_commands(world: &mut AdvancedSurfacingWorld) {
    let doc_id = world.doc_id();
    let (stitched_key, face_keys) = {
        let host = world.host();
        let bodies: BodyListResult = wire_call(&host, METHOD_BODY_LIST, &EmptyObject {}).unwrap();
        let stitched_key = hex_decode(&bodies.bodies.as_ref().unwrap().last().unwrap().key);
        let refs: ReferenceKeysResult =
            wire_call(&host, METHOD_MODEL_REFERENCE_KEYS, &EmptyObject {}).unwrap();
        let stitched_body = refs.bodies.as_ref().unwrap().last().expect("stitched body");
        let face_keys: Vec<Vec<u8>> = stitched_body
            .faces
            .as_ref()
            .unwrap()
            .iter()
            .map(|f| hex_decode(&f.key))
            .collect();
        (stitched_key, face_keys)
    };
    assert_eq!(face_keys.len(), 2, "stitched surface should expose 2 faces");
    let inputs = thicken_inputs(stitched_key, face_keys, ThickenOutputMode::Solid, 0.5);
    let prepared = prepare_thicken_offset_definition(
        world.files.workspace().session(doc_id).unwrap().snapshot(),
        &inputs,
    )
    .expect("downstream Thicken must accept stitched surface body");
    world
        .files
        .commands(doc_id)
        .unwrap()
        .run("Thicken Stitched", |snap, ids| prepared.create(snap, ids))
        .expect("commit downstream Thicken");
    let host = world.host();
    assert_healthy(&host);
}

// --- Scenario 2: Stitch two Class-A surfaces into one shell ---

#[given("two surface bodies made by Class-A surface tools sharing an edge")]
fn given_two_surfacing_bodies_sharing_edge(world: &mut AdvancedSurfacingWorld) {
    let z_profile = |_x: f64, y: f64| {
        let t = y / 10.0;
        1.5 * t * (1.0 - t)
    };
    let left = nurbs_patch_def(0.0, 10.0, 0.0, 10.0, z_profile);
    let right = nurbs_patch_def(10.0, 20.0, 0.0, 10.0, z_profile);
    let host = world.host();
    add_nurbs_base_surface(&host, "PatchLeft", left);
    add_nurbs_base_surface(&host, "PatchRight", right);
    world.stitch_shared_mid = [10.0, 5.0, 0.375];
}

#[when("I run Stitch on them")]
fn when_stitch_two_surfacing_bodies(world: &mut AdvancedSurfacingWorld) {
    let host = world.host();
    add_feature(
        &host,
        featureargs::KIND_STITCH,
        json!({ "tolerance": "0.01 mm", "maintainAsSurface": true }),
    );
    assert_healthy(&host);
}

#[then("one shell results with no free edge on the shared boundary")]
fn then_one_shell_no_free_edge(world: &mut AdvancedSurfacingWorld) {
    let doc_id = world.doc_id();
    let shared_mid = world.stitch_shared_mid;
    assert_stitched_shell_no_shared_free_edge(
        &mut world.files,
        &mut world.replay,
        doc_id,
        shared_mid,
    );
}

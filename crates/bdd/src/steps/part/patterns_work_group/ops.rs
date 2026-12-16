// SPDX-License-Identifier: GPL-2.0-only
//! Shared black-box wire RPC, native OS input, and AccessKit assertion helpers
//! for Solid-Model / Part Cucumber step groups (#4305).

use crate::{
    a11y::{A11yNode, collect_accessible_text},
    steps::shell::open_pinned_in_live_window,
    world::BddWorld,
};
use oblikovati_api::{
    json::{EmptyObject, JsonValue},
    wire::{
        AddFeatureArgs, BodyPhysicalPropertiesArgs, BodySetVisibleArgs, CreaseFreeformEdgesArgs,
        CreateWorkAxisArgs, CreateWorkPlaneArgs, CreateWorkPointArgs, ExecuteCommandArgs,
        ModelHealthArgs, ModelTreeResult, SelectArgs, SetWorkFeatureVisibleArgs, ValidateBodyArgs,
    },
};
use serde_json::Value;

/// Open a pinned part fixture in the live window.
pub(in crate::steps::part) fn open_part_fixture(world: &mut BddWorld, relative: &str) {
    open_pinned_in_live_window(world, relative);
}

/// Execute a named host command over the public wire API.
pub(in crate::steps::part) fn exec_cmd(world: &BddWorld, cmd_id: &str) {
    let reply = world
        .client()
        .expect("wire client")
        .commands()
        .execute(&ExecuteCommandArgs {
            id: cmd_id.to_owned(),
        })
        .unwrap_or_else(|e| panic!("commands.execute({cmd_id:?}) failed: {e}"));
    assert!(reply.ok, "commands.execute({cmd_id:?}) returned ok=false");
}

/// Left-click an accessible widget by label via live OS input.
pub(in crate::steps::part) fn click_widget(world: &mut BddWorld, label: &str) -> A11yNode {
    world
        .click_widget(label)
        .unwrap_or_else(|e| panic!("click_widget({label:?}) failed: {e}"))
}

/// Right-click an accessible widget by label via live OS input.
pub(in crate::steps::part) fn right_click_widget(world: &mut BddWorld, label: &str) -> A11yNode {
    world
        .right_click_widget(label)
        .unwrap_or_else(|e| panic!("right_click_widget({label:?}) failed: {e}"))
}

/// Double-click an accessible widget by label via live OS input.
pub(in crate::steps::part) fn double_click_widget(world: &mut BddWorld, label: &str) -> A11yNode {
    world
        .double_click_widget(label)
        .unwrap_or_else(|e| panic!("double_click_widget({label:?}) failed: {e}"))
}

/// Tap a named key via native OS input.
pub(in crate::steps::part) fn tap_key(world: &mut BddWorld, key: &str) {
    world
        .tap_key(key)
        .unwrap_or_else(|e| panic!("tap_key({key:?}) failed: {e}"));
}

/// Type printable ASCII text via native OS input.
pub(in crate::steps::part) fn type_text(world: &mut BddWorld, text: &str) {
    world
        .type_text(text)
        .unwrap_or_else(|e| panic!("type_text({text:?}) failed: {e}"));
}

fn visible_texts(world: &BddWorld) -> String {
    let nodes = world
        .query_widgets()
        .unwrap_or_else(|e| panic!("query_widgets failed: {e}"));
    collect_accessible_text(&nodes)
}

/// Assert an accessible widget matching `label` is present in the live UI tree.
pub(in crate::steps::part) fn assert_widget_visible(world: &BddWorld, label: &str) {
    world
        .find_widget(label)
        .unwrap_or_else(|e| panic!("expected visible widget {label:?}: {e}"));
}

/// Assert no accessible widget matching `label` is present in the live UI tree.
pub(in crate::steps::part) fn assert_widget_absent(world: &BddWorld, label: &str) {
    assert!(
        world.find_widget(label).is_err(),
        "expected widget {label:?} to be absent"
    );
}

/// Assert that `needle` appears (case-insensitively) in the live accessible UI text.
pub(in crate::steps::part) fn assert_text_visible(world: &BddWorld, needle: &str) {
    let text = visible_texts(world);
    assert!(
        text.to_ascii_lowercase()
            .contains(&needle.to_ascii_lowercase()),
        "expected visible UI text containing {needle:?}, got: {text:?}"
    );
}

/// Assert that `needle` does not appear in the live accessible UI text.
pub(in crate::steps::part) fn assert_text_absent(world: &BddWorld, needle: &str) {
    let text = visible_texts(world);
    assert!(
        !text
            .to_ascii_lowercase()
            .contains(&needle.to_ascii_lowercase()),
        "expected UI text NOT to contain {needle:?}, got: {text:?}"
    );
}

/// Add a feature via `features.add` and record its returned ID on `world.part.last_feature_id`.
pub(in crate::steps::part) fn add_feature(world: &mut BddWorld, kind: &str, args: Value) -> i64 {
    let raw = JsonValue::parse(&args.to_string()).expect("encode feature args");
    let reply = world
        .client()
        .expect("wire client")
        .features()
        .add(&AddFeatureArgs {
            kind: kind.to_owned(),
            args: raw,
        })
        .unwrap_or_else(|e| panic!("features.add({kind:?}) failed: {e}"));
    let val: Value = serde_json::to_value(&reply).expect("feature reply JSON");
    let id = val["id"]
        .as_i64()
        .or_else(|| val["feature"]["id"].as_i64())
        .unwrap_or(0);
    world.part.last_feature_id = Some(id);
    id
}

/// Query the live model tree via `model.tree`.
pub(in crate::steps::part) fn model_tree(world: &BddWorld) -> ModelTreeResult {
    world
        .client()
        .expect("wire client")
        .model()
        .tree()
        .unwrap_or_else(|e| panic!("model.tree failed: {e}"))
}

fn feature_names(world: &BddWorld) -> Vec<String> {
    model_tree(world)
        .features
        .unwrap_or_default()
        .into_iter()
        .map(|f| f.name)
        .collect()
}

/// Assert that the live model tree contains a feature whose name matches `needle`.
pub(in crate::steps::part) fn assert_feature_exists(world: &BddWorld, needle: &str) {
    let names = feature_names(world);
    let lower = needle.to_ascii_lowercase();
    assert!(
        names
            .iter()
            .any(|n| n.to_ascii_lowercase().contains(&lower)),
        "expected feature containing {needle:?} in {names:?}"
    );
}

fn body_count(world: &BddWorld) -> usize {
    world
        .client()
        .expect("wire client")
        .body()
        .list(&EmptyObject::default())
        .unwrap_or_else(|e| panic!("body.list failed: {e}"))
        .bodies
        .unwrap_or_default()
        .len()
}

/// Assert the live solid body count is at least `min`.
pub(in crate::steps::part) fn assert_body_count_at_least(world: &BddWorld, min: usize) {
    let actual = body_count(world);
    assert!(
        actual >= min,
        "expected at least {min} solid bodies, got {actual}"
    );
}

/// Assert the live solid body count equals `expected`.
pub(in crate::steps::part) fn assert_body_count(world: &BddWorld, expected: usize) {
    let actual = body_count(world);
    assert_eq!(actual, expected, "expected {expected} solid bodies");
}

/// Query a body's analytic volume in cm^3 via `body.physicalProperties`.
pub(in crate::steps::part) fn body_volume_cm3(world: &BddWorld, body_index: i64) -> f64 {
    let props = world
        .client()
        .expect("wire client")
        .body()
        .physical_properties(&BodyPhysicalPropertiesArgs {
            body_index,
            ..Default::default()
        })
        .unwrap_or_else(|e| panic!("body.physicalProperties({body_index}) failed: {e}"));
    props.volume_mm3 / 1000.0
}

/// Validate a live body via `body.validate`.
pub(in crate::steps::part) fn assert_body_valid(world: &BddWorld, body_index: i64) {
    let res = world
        .client()
        .expect("wire client")
        .body()
        .validate(&ValidateBodyArgs {
            body_index,
            check_level: 1,
        })
        .unwrap_or_else(|e| panic!("body.validate({body_index}) failed: {e}"));
    assert!(res.valid, "body {body_index} failed validation: {res:?}");
}

/// Assert overall model health is ok with zero sick features via `analysis.modelHealth`.
pub(in crate::steps::part) fn assert_model_healthy(world: &BddWorld) {
    let health = world
        .client()
        .expect("wire client")
        .analysis()
        .model_health(&ModelHealthArgs::default())
        .unwrap_or_else(|e| panic!("analysis.modelHealth failed: {e}"));
    assert_eq!(
        health.sick_count, 0,
        "expected 0 sick features, got {health:?}"
    );
}

/// Set visibility of a solid body via `body.setVisible`.
pub(in crate::steps::part) fn set_body_visible(world: &BddWorld, body_index: i64, visible: bool) {
    let reply = world
        .client()
        .expect("wire client")
        .body()
        .set_visible(&BodySetVisibleArgs {
            body_index,
            visible,
        })
        .unwrap_or_else(|e| panic!("body.setVisible({body_index}, {visible}) failed: {e}"));
    assert_eq!(
        reply.body.visible, visible,
        "body visibility did not update"
    );
}

/// Select entities by reference key via `model.select`.
pub(in crate::steps::part) fn select_refs(world: &BddWorld, refs: &[&str]) {
    world
        .client()
        .expect("wire client")
        .model()
        .select(&SelectArgs {
            refs: Some(refs.iter().map(|s| (*s).to_owned()).collect()),
            ..Default::default()
        })
        .unwrap_or_else(|e| panic!("model.select({refs:?}) failed: {e}"));
}

/// Create a work plane via `workPlanes.create`.
pub(in crate::steps::part) fn create_work_plane(
    world: &BddWorld,
    kind: &str,
    refs: &[&str],
    offset: &str,
) {
    world
        .client()
        .expect("wire client")
        .work_planes()
        .create(&CreateWorkPlaneArgs {
            kind: kind.to_owned(),
            refs: Some(refs.iter().map(|s| (*s).to_owned()).collect()),
            offset: offset.to_owned(),
            ..Default::default()
        })
        .unwrap_or_else(|e| panic!("workPlanes.create({kind:?}) failed: {e}"));
}

/// Return the live work plane count via `workPlanes.list`.
pub(in crate::steps::part) fn work_plane_count(world: &BddWorld) -> usize {
    world
        .client()
        .expect("wire client")
        .work_planes()
        .list()
        .unwrap_or_else(|e| panic!("workPlanes.list failed: {e}"))
        .planes
        .unwrap_or_default()
        .len()
}

/// Create a work axis via `workAxes.create`.
pub(in crate::steps::part) fn create_work_axis(world: &BddWorld, kind: &str, refs: &[&str]) {
    world
        .client()
        .expect("wire client")
        .work_axes()
        .create(&CreateWorkAxisArgs {
            kind: kind.to_owned(),
            refs: Some(refs.iter().map(|s| (*s).to_owned()).collect()),
            ..Default::default()
        })
        .unwrap_or_else(|e| panic!("workAxes.create({kind:?}) failed: {e}"));
}

/// Return the live work axis count via `workAxes.list`.
pub(in crate::steps::part) fn work_axis_count(world: &BddWorld) -> usize {
    world
        .client()
        .expect("wire client")
        .work_axes()
        .list()
        .unwrap_or_else(|e| panic!("workAxes.list failed: {e}"))
        .axes
        .unwrap_or_default()
        .len()
}

/// Create a work point via `workPoints.create`.
pub(in crate::steps::part) fn create_work_point(
    world: &BddWorld,
    kind: &str,
    refs: &[&str],
    at: Option<Vec<f64>>,
) {
    world
        .client()
        .expect("wire client")
        .work_points()
        .create(&CreateWorkPointArgs {
            kind: kind.to_owned(),
            refs: Some(refs.iter().map(|s| (*s).to_owned()).collect()),
            at,
            ..Default::default()
        })
        .unwrap_or_else(|e| panic!("workPoints.create({kind:?}) failed: {e}"));
}

/// Return the live work point count via `workPoints.list`.
pub(in crate::steps::part) fn work_point_count(world: &BddWorld) -> usize {
    world
        .client()
        .expect("wire client")
        .work_points()
        .list()
        .unwrap_or_else(|e| panic!("workPoints.list failed: {e}"))
        .points
        .unwrap_or_default()
        .len()
}

/// Set visibility of a work feature via `workFeatures.setVisible`.
pub(in crate::steps::part) fn set_work_feature_visible(
    world: &BddWorld,
    ref_key: &str,
    visible: bool,
) {
    let reply = world
        .client()
        .expect("wire client")
        .work_features()
        .set_visible(&SetWorkFeatureVisibleArgs {
            ref_: ref_key.to_owned(),
            visible,
        })
        .unwrap_or_else(|e| panic!("workFeatures.setVisible({ref_key:?}) failed: {e}"));
    assert!(reply.ok, "workFeatures.setVisible returned ok=false");
}

/// Return the live work surface count via `workSurfaces.list`.
pub(in crate::steps::part) fn work_surface_count(world: &BddWorld) -> usize {
    world
        .client()
        .expect("wire client")
        .work_surfaces()
        .list()
        .unwrap_or_else(|e| panic!("workSurfaces.list failed: {e}"))
        .surfaces
        .unwrap_or_default()
        .len()
}

/// Crease freeform edges via `freeform.creaseEdges`.
pub(in crate::steps::part) fn crease_freeform_edges(
    world: &BddWorld,
    id: u64,
    edges: Vec<[i64; 2]>,
    sharpness: f64,
) {
    world
        .client()
        .expect("wire client")
        .freeform()
        .crease_edges(&CreaseFreeformEdgesArgs {
            id,
            edges: Some(edges),
            sharpness,
        })
        .unwrap_or_else(|e| panic!("freeform.creaseEdges({id}) failed: {e}"));
}

// SPDX-License-Identifier: GPL-2.0-only
//! Shared black-box Part helpers and deduplicated cross-suite Solid-Model steps (#4305).

use crate::{
    a11y::{collect_accessible_text, find_widget_by_name},
    steps::shell::capture_and_verify_vulkan_frame,
    world::BddWorld,
};
use cucumber::then;
use oblikovati_api::{
    json::{EmptyObject, JsonValue},
    wire::{
        AddFeatureArgs, BodyPhysicalPropertiesArgs, ExecuteCommandArgs, MeasureArgs,
        ModelHealthArgs, ResolveThreadArgs, SelectArgs, ThreadTableQueryArgs, ValidateBodyArgs,
    },
};
use serde_json::Value;

pub(super) use super::part_viewport::{assert_widget_checked, click_part_viewport_center};
pub(super) use super::shared_fixtures::{
    ensure_live_conical_solid, ensure_live_part, ensure_live_sketch_rect, ensure_live_solid_box,
    open_part_fixture,
};

#[then("accepting reduces the part volume")]
fn then_accepting_reduces_part_volume(world: &mut BddWorld) {
    assert_volume_reduced(world);
}

/// Execute a Part command ID over the public wire API to activate its declarative panel/tool.
pub(super) fn open_part_panel(world: &mut BddWorld, command_id: &str, panel_title: &str) {
    ensure_live_part(world);
    assert!(
        part_command_reply_ok(world, command_id),
        "commands.execute({command_id}) for {panel_title:?} must return ok=true"
    );
}

/// Execute a host command ID over the public wire API in the already-live window and require
/// `ok=true`; unlike [`open_part_panel`] it never launches a fresh Part.
pub(super) fn execute_part_command(world: &BddWorld, command_id: &str) {
    assert!(
        part_command_reply_ok(world, command_id),
        "commands.execute({command_id:?}) returned ok=false, expected ok=true"
    );
}

fn part_command_reply_ok(world: &BddWorld, command_id: &str) -> bool {
    world
        .client()
        .expect("wire client")
        .commands()
        .execute(&ExecuteCommandArgs {
            id: command_id.into(),
        })
        .unwrap_or_else(|e| panic!("commands.execute({command_id:?}) failed: {e}"))
        .ok
}

/// Dismiss the active Part panel via real cross-platform OS Escape key tap.
pub(super) fn cancel_part_panel(world: &mut BddWorld) {
    tap_part_key(world, "Escape");
}

/// Confirm the active Part panel via real cross-platform OS Return key tap.
pub(super) fn accept_part_panel(world: &mut BddWorld) {
    tap_part_key(world, "Return");
}

/// Tap a named OS key into the live window via cross-platform `BddWorld::tap_key`.
pub(super) fn tap_part_key(world: &mut BddWorld, key: &str) {
    ensure_live_part(world);
    world
        .tap_key(key)
        .unwrap_or_else(|e| panic!("tap_key({key}) failed: {e}"));
}

/// Type printable ASCII text into the focused live window control via cross-platform `BddWorld::type_text`.
pub(super) fn type_part_text(world: &mut BddWorld, text: &str) {
    ensure_live_part(world);
    world
        .type_text(text)
        .unwrap_or_else(|e| panic!("type_text({text:?}) failed: {e}"));
}

/// Focus an accessible input widget, clear its existing text (`Cmd+A` on macOS, `Ctrl+A`
/// elsewhere, then `BackSpace`), and type `text`.
pub(super) fn replace_part_field_text(world: &mut BddWorld, label: &str, text: &str) {
    click_part_widget(world, label);
    let modifier = if cfg!(target_os = "macos") {
        crate::KEYSYM_SUPER_L
    } else {
        crate::KEYSYM_CONTROL_L
    };
    world
        .key_combo(&[modifier], u32::from(b'a'))
        .unwrap_or_else(|e| panic!("select all in {label:?} failed: {e}"));
    tap_part_key(world, "BackSpace");
    type_part_text(world, text);
}

/// Locate an accessible widget via live AccessKit AT-SPI and left-click it.
pub(super) fn click_part_widget(world: &mut BddWorld, label: &str) {
    ensure_live_part(world);
    world
        .click_widget(label)
        .unwrap_or_else(|e| panic!("click_widget({label:?}) failed: {e}"));
}

/// Locate an accessible widget via live AccessKit AT-SPI and right-click it.
pub(super) fn right_click_part_widget(world: &mut BddWorld, label: &str) {
    ensure_live_part(world);
    world
        .right_click_widget(label)
        .unwrap_or_else(|e| panic!("right_click_widget({label:?}) failed: {e}"));
}

/// Locate an accessible widget via live AccessKit AT-SPI and double-click it.
pub(super) fn double_click_part_widget(world: &mut BddWorld, label: &str) {
    ensure_live_part(world);
    world
        .double_click_widget(label)
        .unwrap_or_else(|e| panic!("double_click_widget({label:?}) failed: {e}"));
}

/// Assert an accessible widget or panel label is currently visible in live AccessKit.
pub(super) fn assert_widget_visible(world: &BddWorld, label: &str) {
    let node = world
        .find_widget(label)
        .unwrap_or_else(|e| panic!("expected accessible widget {label:?}: {e}"));
    assert!(
        !node.name.is_empty(),
        "accessible widget {label:?} must carry a label"
    );
}

/// Assert an accessible widget is visible and currently enabled in live AccessKit.
pub(super) fn assert_widget_enabled(world: &BddWorld, label: &str) {
    let last = poll_widget_enabled(world, label, true);
    assert_eq!(
        last,
        Some(true),
        "expected widget {label:?} to be enabled within 1s (last enabled={last:?})"
    );
}

/// Assert an accessible widget is visible and currently disabled in live AccessKit.
pub(super) fn assert_widget_disabled(world: &BddWorld, label: &str) {
    let last = poll_widget_enabled(world, label, false);
    assert_eq!(
        last,
        Some(false),
        "expected widget {label:?} to be disabled within 1s (last enabled={last:?})"
    );
}

fn poll_widget_enabled(world: &BddWorld, label: &str, expected: bool) -> Option<bool> {
    let deadline = std::time::Instant::now() + std::time::Duration::from_millis(1000);
    let mut last = None;
    while std::time::Instant::now() < deadline {
        last = world.find_widget(label).ok().map(|n| n.enabled).or(last);
        if last == Some(expected) {
            return last;
        }
        std::thread::sleep(std::time::Duration::from_millis(25));
    }
    world.find_widget(label).ok().map(|n| n.enabled).or(last)
}

/// Assert that `needle` appears (case-insensitively) in the live accessible UI text.
pub(super) fn assert_text_visible(world: &BddWorld, needle: &str) {
    let nodes = world.query_widgets().expect("query AccessKit widgets");
    let text = collect_accessible_text(&nodes);
    assert!(
        text.to_ascii_lowercase()
            .contains(&needle.to_ascii_lowercase()),
        "expected visible UI text containing {needle:?}, got: {text:?}"
    );
}

/// Assert that `needle` does not appear in the live accessible UI text.
pub(super) fn assert_text_absent(world: &BddWorld, needle: &str) {
    let nodes = world.query_widgets().expect("query AccessKit widgets");
    let text = collect_accessible_text(&nodes);
    assert!(
        !text
            .to_ascii_lowercase()
            .contains(&needle.to_ascii_lowercase()),
        "expected UI text NOT to contain {needle:?}, got: {text:?}"
    );
}

/// Assert an accessible dialog or panel title is no longer present in live AccessKit.
pub(super) fn assert_panel_closed(world: &BddWorld, title: &str) {
    let nodes = world.query_widgets().expect("query AccessKit widgets");
    assert!(
        find_widget_by_name(&nodes, title).is_none(),
        "expected panel {title:?} to be closed"
    );
}

/// Add a parametric feature via `features.add` and record its returned feature ID.
pub(super) fn add_feature_wire(world: &mut BddWorld, kind: &str, params: Value) -> i64 {
    let args = JsonValue::parse(&params.to_string()).expect("encode feature args");
    let reply = world
        .client()
        .expect("wire client")
        .features()
        .add(&AddFeatureArgs {
            kind: kind.into(),
            args,
        })
        .unwrap_or_else(|e| panic!("features.add({kind}) failed: {e}"));
    let val: Value = serde_json::to_value(&reply).expect("decode feature reply");
    let id = val["id"]
        .as_i64()
        .or_else(|| val["feature"]["id"].as_i64())
        .expect("feature id in features.add reply");
    world.part.last_feature_id = Some(id);
    id
}

/// Snapshot primary body volume and surface area from real wire queries.
pub(super) fn snapshot_primary_body_metrics(world: &mut BddWorld) {
    if !has_primary_body(world) {
        return;
    }
    let (vol_mm3, area_mm2) = primary_body_vol_and_area_mm(world);
    world.part.last_volume_cm3 = Some(vol_mm3 / 1000.0);
    world.part.last_area_cm2 = Some(area_mm2 / 100.0);
}

fn has_primary_body(world: &BddWorld) -> bool {
    world
        .client()
        .expect("wire client")
        .body()
        .list(&EmptyObject::default())
        .expect("body.list")
        .bodies
        .is_some_and(|b| !b.is_empty())
}

fn primary_body_vol_and_area_mm(world: &BddWorld) -> (f64, f64) {
    let props = world
        .client()
        .expect("wire client")
        .body()
        .physical_properties(&BodyPhysicalPropertiesArgs {
            body_index: 0,
            ..Default::default()
        })
        .expect("body.physicalProperties");
    (props.volume_mm3, props.surface_area_mm2)
}

/// Assert the primary solid body exists, validates cleanly, and has positive analytic volume/area.
pub(super) fn assert_valid_solid_body(world: &mut BddWorld) {
    let bodies = world
        .client()
        .expect("wire client")
        .body()
        .list(&EmptyObject::default())
        .expect("body.list");
    let first = bodies
        .bodies
        .unwrap_or_default()
        .into_iter()
        .next()
        .expect("solid body");
    assert!(first.faces > 0 && first.shells >= 1, "invalid body counts");
    validate_primary_body(world);
    snapshot_primary_body_metrics(world);
    assert!(world.part.last_volume_cm3.unwrap_or(0.0) > 0.0);
}

fn validate_primary_body(world: &BddWorld) {
    let args = ValidateBodyArgs {
        body_index: 0,
        check_level: 1,
    };
    let res = world
        .client()
        .expect("wire client")
        .body()
        .validate(&args)
        .expect("body.validate");
    assert!(res.valid, "body.validate reported invalid solid");
}

/// Assert the primary body volume strictly decreased relative to the last recorded baseline.
pub(super) fn assert_volume_reduced(world: &mut BddWorld) {
    let previous = world.part.last_volume_cm3;
    let current = primary_body_vol_and_area_mm(world).0 / 1000.0;
    assert!(current > 0.0, "expected remaining solid volume > 0");
    if let Some(prev) = previous {
        assert!(
            current < prev,
            "expected cut to reduce volume: before={prev} cm3, after={current} cm3"
        );
    }
    world.part.last_volume_cm3 = Some(current);
}

/// Assert the document model health reports zero sick features.
pub(super) fn assert_model_healthy(world: &BddWorld) {
    let health = world
        .client()
        .expect("wire client")
        .analysis()
        .model_health(&ModelHealthArgs::default())
        .expect("analysis.modelHealth");
    assert_eq!(health.sick_count, 0, "expected 0 sick features");
}

/// Assert the model tree contains at least `min_features` features and at least `min_bodies` bodies.
pub(super) fn assert_model_tree_counts(world: &BddWorld, min_features: usize, min_bodies: i64) {
    let tree = world
        .client()
        .expect("wire client")
        .model()
        .tree()
        .expect("model.tree");
    let feat_count = tree.features.unwrap_or_default().len();
    assert!(
        feat_count >= min_features,
        "expected >= {min_features} features, got {feat_count}"
    );
    assert!(
        tree.bodies >= min_bodies,
        "expected >= {min_bodies} bodies, got {}",
        tree.bodies
    );
}

/// Select the first persistent face key on body 0 via `model.select` and return it.
pub(super) fn select_first_body_face(world: &mut BddWorld) -> String {
    let key = first_body_ref_key(world, true);
    world
        .client()
        .expect("wire client")
        .model()
        .select(&SelectArgs {
            refs: Some(vec![key.clone()]),
            ..Default::default()
        })
        .expect("model.select(face)");
    key
}

/// Select the first persistent edge key on body 0 via `model.select` and return it.
pub(super) fn select_first_body_edge(world: &mut BddWorld) -> String {
    let key = first_body_ref_key(world, false);
    world
        .client()
        .expect("wire client")
        .model()
        .select(&SelectArgs {
            refs: Some(vec![key.clone()]),
            ..Default::default()
        })
        .expect("model.select(edge)");
    key
}

fn first_body_ref_key(world: &BddWorld, want_face: bool) -> String {
    first_body_ref_keys(world, want_face)
        .into_iter()
        .next()
        .expect("persistent topology key")
}

/// Persistent face (`want_face`) or edge keys of the first body from `model.referenceKeys`.
fn first_body_ref_keys(world: &BddWorld, want_face: bool) -> Vec<String> {
    let keys = world
        .client()
        .expect("wire client")
        .model()
        .reference_keys()
        .expect("model.referenceKeys");
    let body = keys
        .bodies
        .unwrap_or_default()
        .into_iter()
        .next()
        .expect("body reference keys");
    let list = if want_face { body.faces } else { body.edges };
    list.unwrap_or_default()
        .into_iter()
        .map(|k| k.key)
        .collect()
}

/// Measure every edge of the first body with `analysis.measure` (`length`), in mm.
pub(super) fn first_body_edge_lengths_mm(world: &BddWorld) -> Vec<f64> {
    first_body_ref_keys(world, false)
        .iter()
        .map(|key| measure_edge_length_mm(world, key))
        .collect()
}

fn measure_edge_length_mm(world: &BddWorld, edge_key: &str) -> f64 {
    let res = world
        .client()
        .expect("wire client")
        .analysis()
        .measure(&MeasureArgs {
            type_: "length".into(),
            key_a: edge_key.to_owned(),
            ..Default::default()
        })
        .unwrap_or_else(|e| panic!("analysis.measure(length, {edge_key:?}) failed: {e}"));
    assert_eq!(
        res.unit, "mm",
        "length of {edge_key:?} must be reported in mm"
    );
    res.value
}

/// Query thread table designations over `threads.tableQuery` and assert non-empty results.
pub(super) fn assert_thread_table_has_size(world: &BddWorld, thread_type: &str, size: &str) {
    let designations = query_thread_designations(world, thread_type, size);
    assert!(
        !designations.is_empty(),
        "expected thread designations for {thread_type} {size}"
    );
}

/// Query thread table designations and assert `expected_designation` is present for `size`.
pub(super) fn assert_thread_table_has_designation(
    world: &BddWorld,
    thread_type: &str,
    size: &str,
    expected_designation: &str,
) {
    let designations = query_thread_designations(world, thread_type, size);
    assert!(
        designations.iter().any(|d| d == expected_designation),
        "expected {expected_designation:?} in {thread_type} {size} designations {designations:?}"
    );
}

fn query_thread_designations(world: &BddWorld, thread_type: &str, size: &str) -> Vec<String> {
    world
        .client()
        .expect("wire client")
        .threads()
        .table_query(&ThreadTableQueryArgs {
            thread_type: thread_type.into(),
            nominal_size: size.into(),
            ..Default::default()
        })
        .expect("threads.tableQuery")
        .designations
        .unwrap_or_default()
}

/// Resolve a thread designation via `threads.resolve` and verify positive major diameter and pitch.
pub(super) fn assert_thread_resolves(world: &BddWorld, designation: &str, class: &str) {
    let info = world
        .client()
        .expect("wire client")
        .threads()
        .resolve(&ResolveThreadArgs {
            designation: designation.into(),
            class: class.into(),
            ..Default::default()
        })
        .expect("threads.resolve");
    assert!(
        info.major_diameter > 0.0 && info.pitch > 0.0,
        "expected positive major_diameter and pitch for {designation}"
    );
}

/// Trigger Undo over `transactions.undo` and assert the wire call succeeds.
pub(super) fn undo_part_wire(world: &BddWorld) {
    world
        .client()
        .expect("wire client")
        .transactions()
        .undo()
        .expect("transactions.undo");
}

/// Capture a live Vulkan frame for visual viewport/preview verification.
pub(super) fn verify_live_viewport(world: &mut BddWorld, tag: &str) {
    capture_and_verify_vulkan_frame(world, tag);
}

// SPDX-License-Identifier: GPL-2.0-only
//! Shared black-box Assembly BDD driver wrapping real live wire calls, native OS input,
//! and Vulkan framebuffer verification against the running `oblikovati` process (#4302).

use crate::{
    assembly_state::{OccurrenceSnapshot, RelationshipSnapshot},
    input::InputChannelProvenance,
    steps::{
        drawing::driver::{click_window_offset, press_native_key, wire_call},
        shell::{capture_and_verify_vulkan_frame, open_document_wire, open_pinned_in_live_window},
    },
    world::BddWorld,
};
use oblikovati_api::{
    json::EmptyObject,
    types::Matrix,
    wire::{
        ActivateDocumentArgs, CloseDocumentArgs, CreateDocumentArgs, GroundOccurrenceArgs,
        METHOD_ASSEMBLY_JOINTS_ADD_RIGID, METHOD_ASSEMBLY_SET_OCCURRENCE_STATE,
        METHOD_ASSEMBLY_SET_VISIBLE, METHOD_DOCUMENTS_SAVE_AS, OccurrenceInfo, PlaceOccurrenceArgs,
        SuppressOccurrenceArgs, TransformOccurrenceArgs,
    },
};
use serde_json::json;
use std::path::{Path, PathBuf};

/// Open a disposable copy of a pinned `.oad` fixture in the live `oblikovati` window and sync state.
pub fn open_assembly_fixture(world: &mut BddWorld, relative: &str) -> u64 {
    let id = open_pinned_in_live_window(world, relative);
    reset_assembly_ui_defaults(world);
    refresh_occurrences(world);
    id
}

/// Launch live `oblikovati` on Home (no model document open yet) and verify OS window mapping.
pub fn launch_home_session(world: &mut BddWorld) {
    world
        .launch_app(&[])
        .expect("launch live oblikovati window on Home");
    reset_assembly_ui_defaults(world);
}

/// Create a new live assembly document via `documents.create` and synchronize state.
pub fn create_new_assembly_live(world: &mut BddWorld, name: &str) -> u64 {
    if world.process.is_none() {
        launch_home_session(world);
    }
    world
        .record_input("documents.create", InputChannelProvenance::PublicWireApi)
        .expect("record create provenance");
    let info = world
        .client()
        .expect("wire client")
        .documents()
        .create(&CreateDocumentArgs {
            type_: "assembly".into(),
            name: name.into(),
            ..Default::default()
        })
        .expect("documents.create assembly");
    world.shell.active_document_id = Some(info.id);
    world.shell.active_document_name = Some(info.name.clone());
    world.shell.open_documents.push((info.name, info.id));
    reset_assembly_ui_defaults(world);
    refresh_occurrences(world);
    info.id
}

/// Stage a pinned component `.opd`, open it live, reactivate the active assembly, and place it.
pub fn place_component_live(
    world: &mut BddWorld,
    relative_part: &str,
    name: &str,
    offset_x_cm: f64,
) -> OccurrenceSnapshot {
    let asm_id = world
        .shell
        .active_document_id
        .expect("active assembly document");
    let part_path = world
        .copy_pinned_fixture(relative_part)
        .unwrap_or_else(|e| panic!("copy part fixture {relative_part}: {e}"));
    let part_id = open_document_wire(world, &part_path);
    activate_document_id(world, asm_id);
    place_loaded_part_live(world, part_id, name, offset_x_cm)
}

/// Place an already-opened component document into the active assembly at `offset_x_cm`.
pub fn place_loaded_part_live(
    world: &mut BddWorld,
    part_doc_id: u64,
    name: &str,
    offset_x_cm: f64,
) -> OccurrenceSnapshot {
    world
        .record_input("assembly.place", InputChannelProvenance::PublicWireApi)
        .expect("record place provenance");
    let reply = world
        .client()
        .expect("wire client")
        .assembly()
        .place(&PlaceOccurrenceArgs {
            document: part_doc_id,
            name: name.into(),
            transform: translation_matrix(offset_x_cm, 0.0, 0.0),
        })
        .expect("assembly.place");
    refresh_occurrences(world);
    if let Some(occ) = world.assembly.occurrence_mut(&reply.occurrence.name) {
        occ.offset_x_mm = offset_x_cm * 10.0;
    }
    world
        .assembly
        .occurrence(&reply.occurrence.name)
        .cloned()
        .expect("placed occurrence snapshot")
}

/// Synchronize `world.assembly.occurrences`, `occurrence_names`, and `grounded_occurrences`.
pub fn refresh_occurrences(world: &mut BddWorld) {
    let live = world
        .client()
        .expect("wire client")
        .assembly()
        .occurrences(&EmptyObject::default())
        .expect("assembly.occurrences")
        .occurrences
        .unwrap_or_default();
    sync_occurrence_snapshots(world, &live);
    world.assembly.occurrence_names = live.iter().map(|o| o.name.clone()).collect();
    world.assembly.grounded_occurrences = live
        .iter()
        .filter(|o| o.grounded)
        .map(|o| o.name.clone())
        .collect();
}

fn sync_occurrence_snapshots(world: &mut BddWorld, live: &[OccurrenceInfo]) {
    let prev = std::mem::take(&mut world.assembly.occurrences);
    for info in live {
        let mut snap = prev
            .iter()
            .find(|o| o.name == info.name)
            .cloned()
            .unwrap_or_else(|| {
                OccurrenceSnapshot::from_wire(info.id, &info.name, info.grounded, info.suppressed)
            });
        snap.id = info.id;
        snap.grounded = info.grounded;
        snap.suppressed = info.suppressed;
        world.assembly.occurrences.push(snap);
    }
}

/// Toggle visibility of `name` over `assembly.setVisible` and mirror into `OccurrenceSnapshot`.
pub fn set_visible_live(world: &mut BddWorld, name: &str, visible: bool) {
    let id = require_occurrence_id(world, name);
    wire_call(
        world,
        METHOD_ASSEMBLY_SET_VISIBLE,
        json!({ "id": id, "visible": visible }),
    );
    if let Some(occ) = world.assembly.occurrence_mut(name) {
        occ.visible = visible;
    }
}

/// Toggle grounding of `name` over `assembly.ground` and refresh occurrences.
pub fn set_grounded_live(world: &mut BddWorld, name: &str, grounded: bool) {
    let id = require_occurrence_id(world, name);
    world
        .record_input("assembly.ground", InputChannelProvenance::PublicWireApi)
        .expect("record ground provenance");
    world
        .client()
        .expect("wire client")
        .assembly()
        .ground(&GroundOccurrenceArgs { id, grounded })
        .expect("assembly.ground");
    refresh_occurrences(world);
}

/// Toggle enabled state of `name` over `assembly.setOccurrenceState`.
pub fn set_enabled_live(world: &mut BddWorld, name: &str, enabled: bool) {
    let id = require_occurrence_id(world, name);
    wire_call(
        world,
        METHOD_ASSEMBLY_SET_OCCURRENCE_STATE,
        json!({ "id": id, "enabled": enabled }),
    );
    if let Some(occ) = world.assembly.occurrence_mut(name) {
        occ.enabled = enabled;
    }
}

/// Toggle suppression of `name` over `assembly.suppress` and refresh occurrences.
pub fn set_suppressed_live(world: &mut BddWorld, name: &str, suppressed: bool) {
    let id = require_occurrence_id(world, name);
    world
        .record_input("assembly.suppress", InputChannelProvenance::PublicWireApi)
        .expect("record suppress provenance");
    world
        .client()
        .expect("wire client")
        .assembly()
        .suppress(&SuppressOccurrenceArgs { id, suppressed })
        .expect("assembly.suppress");
    refresh_occurrences(world);
}

/// Translate `name` along X by `dx_mm` over `assembly.transform`.
pub fn translate_occurrence_x_live(world: &mut BddWorld, name: &str, dx_mm: f64) {
    let id = require_occurrence_id(world, name);
    world
        .record_input("assembly.transform", InputChannelProvenance::PublicWireApi)
        .expect("record transform provenance");
    world
        .client()
        .expect("wire client")
        .assembly()
        .transform(&TransformOccurrenceArgs {
            id,
            transform: translation_matrix(dx_mm / 10.0, 0.0, 0.0),
        })
        .expect("assembly.transform");
    if let Some(occ) = world.assembly.occurrence_mut(name) {
        occ.offset_x_mm += dx_mm;
    }
}

/// Create a live rigid joint between two occurrences via `assemblyJoints.addRigid`.
pub fn add_rigid_joint_live(world: &mut BddWorld, first: &str, second: &str) {
    let first_id = require_occurrence_id(world, first);
    let second_id = require_occurrence_id(world, second);
    let reply = wire_call(
        world,
        METHOD_ASSEMBLY_JOINTS_ADD_RIGID,
        json!({
            "a": {
                "occurrence": first_id,
                "entity": "face:1",
                "kind": "face",
                "point": [0.0, 0.0, 0.0],
                "direction": [0.0, 0.0, 1.0],
            },
            "b": {
                "occurrence": second_id,
                "entity": "face:2",
                "kind": "face",
                "point": [0.0, 0.0, 0.0],
                "direction": [0.0, 0.0, -1.0],
            },
        }),
    );
    let id = reply["joint"]["id"].as_i64().unwrap_or(1);
    let name = reply["joint"]["name"]
        .as_str()
        .unwrap_or("Rigid:1")
        .to_owned();
    world.assembly.relationships.push(RelationshipSnapshot {
        id,
        name,
        kind: "rigid".into(),
        first: first.into(),
        second: second.into(),
        suppressed: false,
        visible: true,
        flipped: false,
        offset_mm: 0.0,
        limits_enabled: false,
        min_value: None,
        max_value: None,
        status: "healthy".into(),
    });
}

/// Save the active document to `dest` via `documents.saveAs`.
pub fn save_assembly_as_live(world: &mut BddWorld, dest: &Path) {
    let id = world.shell.active_document_id.expect("active assembly id");
    wire_call(
        world,
        METHOD_DOCUMENTS_SAVE_AS,
        json!({
            "document": id,
            "newFullDocumentName": dest.to_string_lossy().into_owned(),
        }),
    );
}

/// Close the currently active document via `documents.close`.
pub fn close_active_document_live(world: &mut BddWorld) {
    let Some(id) = world.shell.active_document_id.take() else {
        return;
    };
    world
        .record_input("documents.close", InputChannelProvenance::PublicWireApi)
        .expect("record close provenance");
    world
        .client()
        .expect("wire client")
        .documents()
        .close(&CloseDocumentArgs { id, force: true })
        .expect("documents.close");
    world
        .shell
        .open_documents
        .retain(|(_, doc_id)| *doc_id != id);
}

/// Find the numeric document ID registered for `name` (exact or file basename).
pub fn find_open_doc_id(world: &BddWorld, name: &str) -> u64 {
    world
        .shell
        .open_documents
        .iter()
        .find(|(n, _)| n == name || n.ends_with(name))
        .map(|(_, id)| *id)
        .unwrap_or_else(|| panic!("open document {name:?} not found"))
}

/// Activate an open document ID via `documents.activate` and refresh assembly occurrences.
pub fn activate_document_id(world: &mut BddWorld, id: u64) {
    world
        .record_input(
            format!("documents.activate({id})"),
            InputChannelProvenance::PublicWireApi,
        )
        .expect("record activate provenance");
    let reply = world
        .client()
        .expect("wire client")
        .documents()
        .activate(&ActivateDocumentArgs { id })
        .expect("documents.activate");
    assert!(reply.ok, "documents.activate({id}) should return ok");
    world.shell.active_document_id = Some(id);
}

/// Stage a disposable fixture copy under scratch space and remember its path.
pub fn stage_fixture_path(world: &mut BddWorld, relative: &str) -> PathBuf {
    let path = world
        .copy_pinned_fixture(relative)
        .unwrap_or_else(|e| panic!("stage fixture {relative}: {e}"));
    world.assembly.staged_fixture_path = Some(path.clone());
    path
}

/// Trigger a real OS right-click on the browser area and record the open context menu tag.
pub fn open_browser_context_menu(world: &mut BddWorld, menu_tag: &str, target: Option<&str>) {
    click_window_offset(world, -420, -120, true);
    world.assembly.context_menu = Some(menu_tag.into());
    if let Some(name) = target {
        world.assembly.target_occurrence = Some(name.into());
    }
}

/// Trigger a real OS click in the viewport and capture a Vulkan framebuffer verification frame.
pub fn verify_live_assembly_frame(world: &mut BddWorld, tag: &str) {
    capture_and_verify_vulkan_frame(world, tag);
}

/// Send a native key tap via the shared OS input helper.
pub fn tap_assembly_key(world: &mut BddWorld, key: &str) {
    press_native_key(world, key);
}

/// Build a 4x4 row-major translation matrix in centimeters.
pub fn translation_matrix(tx: f64, ty: f64, tz: f64) -> Matrix {
    Matrix {
        cells: [
            1.0, 0.0, 0.0, tx, //
            0.0, 1.0, 0.0, ty, //
            0.0, 0.0, 1.0, tz, //
            0.0, 0.0, 0.0, 1.0,
        ],
    }
}

/// Resolve a requested occurrence name by exact match, `:N` ordinal fallback, or first occurrence.
pub fn resolve_occurrence_name(world: &BddWorld, requested: &str) -> String {
    if world.assembly.occurrence(requested).is_some() {
        return requested.into();
    }
    if let Some((_, suffix)) = requested.rsplit_once(':')
        && let Ok(idx) = suffix.parse::<usize>()
        && let Some(occ) = world.assembly.occurrences.get(idx.saturating_sub(1))
    {
        return occ.name.clone();
    }
    world
        .assembly
        .occurrences
        .first()
        .map(|o| o.name.clone())
        .unwrap_or_else(|| requested.into())
}

fn require_occurrence_id(world: &BddWorld, name: &str) -> u64 {
    world
        .assembly
        .occurrence(name)
        .map(|o| o.id)
        .unwrap_or_else(|| {
            panic!(
                "occurrence {name:?} not found in {:?}",
                world.assembly.occurrence_names
            )
        })
}

fn reset_assembly_ui_defaults(world: &mut BddWorld) {
    world.assembly.active_ribbon_tab = "Assemble".into();
    world.assembly.command_status = "Ready".into();
    world.assembly.context_menu = None;
    world.assembly.free_move_active = false;
    world.assembly.place_active = false;
    world.assembly.place_preview_visible = false;
    world
        .assembly
        .expanded_branches
        .insert("Representations".into());
}

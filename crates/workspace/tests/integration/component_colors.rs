// SPDX-License-Identifier: GPL-2.0-only
//! A component of an assembly shows the appearances of its own part.

use crate::{
    host_caller::call,
    mass_rollup_host::{IDENTITY, at_x, create_block_part, create_document, place},
    seq_guids::SeqGuids,
};
use oblikovati_api::{client::Caller, wire::*};
use oblikovati_storage::MemoryDocumentFiles;
use oblikovati_workspace::{Workspace, WorkspaceDisplaySnapshot, WorkspaceHost};
use serde_json::{Value, json};

const RED: [f64; 3] = [0.8, 0.0, 0.0];
const BLUE: [f64; 3] = [0.0, 0.0, 0.6];

/// Two copies of one block of 2 cm in a subassembly. `paint` changes the part before the
/// assemblies exist.
fn nested_blocks(
    paint: impl FnOnce(&dyn Caller),
    change: impl FnOnce(&dyn Caller, u64),
) -> WorkspaceDisplaySnapshot {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = SeqGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "test");
    let part = create_block_part(&host, "Block", None);
    paint(&host);
    let middle = create_document(&host, "assembly", "Middle");
    place(&host, part, "Block:1", IDENTITY);
    place(&host, part, "Block:2", at_x(4.0));
    create_document(&host, "assembly", "Top");
    let placed = place(&host, middle, "Middle:1", at_x(10.0));
    change(&host, placed);
    ws.active_display_snapshot().unwrap().unwrap()
}

fn appearance(host: &dyn Caller, name: &str, [r, g, b]: [f64; 3]) -> Value {
    let new = json!({"baseId": "default", "name": name});
    let made = call(host, METHOD_APPEARANCES_CREATE, new);
    let mut info = call(host, METHOD_APPEARANCES_GET, json!({"id": made["id"]}));
    info["base"]["color"] = json!({"r": r, "g": g, "b": b});
    info["base"]["weight"] = json!(1.0);
    call(host, METHOD_APPEARANCES_UPDATE, info);
    made["id"].clone()
}

fn assign(host: &dyn Caller, scope: &str, key: Value, id: &Value) {
    let request = json!({"scope": scope, "key": key, "appearanceId": id});
    call(host, METHOD_MODEL_ASSIGN_APPEARANCE, request);
}

/// The colors of the picture with the number of triangles of each.
fn colors(shown: &WorkspaceDisplaySnapshot) -> Vec<(Option<[f32; 3]>, usize)> {
    let faces = shown.faces.iter();
    faces
        .map(|it| (it.color.map(|[r, g, b, _]| [r, g, b]), it.triangles.len()))
        .collect()
}

fn single(color: [f64; 3]) -> Option<[f32; 3]> {
    Some(color.map(|value| value as f32))
}

#[test]
fn each_copy_in_a_subassembly_has_the_color_of_its_part() {
    let shown = nested_blocks(
        |host| assign(host, "part", json!(""), &appearance(host, "Red", RED)),
        |_, _| {},
    );
    assert_eq!(colors(&shown), [(single(RED), 12), (single(RED), 12)]);
}

#[test]
fn a_painted_face_keeps_its_color_in_the_assembly() {
    let shown = nested_blocks(
        |host| {
            assign(host, "part", json!(""), &appearance(host, "Red", RED));
            let key = call(host, METHOD_MODEL_REFERENCE_KEYS, json!({}));
            let face = key["bodies"][0]["faces"][0]["key"].clone();
            assert!(face.is_string(), "{key}");
            assign(host, "face", face, &appearance(host, "Blue", BLUE));
        },
        |_, _| {},
    );
    let mut of_one = colors(&shown)[..2].to_vec();
    of_one.sort_by_key(|(_, count)| *count);
    assert_eq!(of_one, [(single(BLUE), 2), (single(RED), 10)]);
    assert_eq!(shown.faces.len(), 4);
}

#[test]
fn the_color_of_a_body_wins_over_the_color_of_the_part() {
    let shown = nested_blocks(
        |host| {
            assign(host, "part", json!(""), &appearance(host, "Red", RED));
            let bodies = call(host, METHOD_BODY_LIST, json!({}));
            let body = bodies["bodies"][0]["key"].clone();
            assert!(body.is_string(), "{bodies}");
            assign(host, "body", body, &appearance(host, "Blue", BLUE));
        },
        |_, _| {},
    );
    assert_eq!(colors(&shown), [(single(BLUE), 12), (single(BLUE), 12)]);
}

#[test]
fn a_block_without_an_appearance_keeps_the_default_color() {
    let shown = nested_blocks(|_| {}, |_, _| {});
    assert_eq!(colors(&shown), [(None, 12), (None, 12)]);
}

#[test]
fn the_active_design_view_wins_over_the_part() {
    let shown = nested_blocks(
        |host| assign(host, "part", json!(""), &appearance(host, "Red", RED)),
        |host, middle| {
            let blue = appearance(host, "Blue", BLUE);
            let made = call(host, METHOD_DESIGN_REPS_CAPTURE, json!({"name": ""}));
            let rep = made["representation"]["id"].clone();
            call(host, METHOD_DESIGN_REPS_ACTIVATE, json!({"id": rep}));
            let paint = json!({"rep": rep, "occurrence": middle, "appearanceId": blue});
            call(host, METHOD_DESIGN_REPS_SET_APPEARANCE, paint);
        },
    );
    assert_eq!(colors(&shown), [(single(BLUE), 12), (single(BLUE), 12)]);
}

#[test]
fn each_copy_is_at_its_own_place() {
    let shown = nested_blocks(|_| {}, |_, _| {});
    let least_x = |at: usize| {
        let corners = shown.faces[at].triangles.iter().flatten();
        corners.map(|corner| corner[0]).fold(f64::MAX, f64::min)
    };
    assert!((least_x(1) - least_x(0) - 4.0).abs() < 1e-9);
}

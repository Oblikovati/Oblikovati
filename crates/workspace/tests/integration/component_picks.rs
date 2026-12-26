// SPDX-License-Identifier: GPL-2.0-only
//! A view line finds components, faces, and edges at their position in the assembly (#4308).

use crate::{
    mass_rollup_host::{at_x, create_block_part, create_document, place},
    seq_guids::SeqGuids,
};
use oblikovati_command_core::SelectorKind;
use oblikovati_storage::MemoryDocumentFiles;
use oblikovati_workspace::{Workspace, WorkspaceHost};

type Files = Workspace<MemoryDocumentFiles>;

/// The first component is a block of 2 cm in a subassembly that starts at x = 5. The second one is
/// a block that is stretched two times along one side and turned by 90 degrees about Y, from x = 10.
fn placed_blocks() -> (Files, [u64; 2]) {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = SeqGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "0.171.0");
    let part = create_block_part(&host, "Block", None);
    let sub = create_document(&host, "assembly", "Sub");
    place(&host, part, "Block:1", at_x(1.0));
    create_document(&host, "assembly", "Top");
    let nested = place(&host, sub, "Sub:1", at_x(4.0));
    let turned = [
        0., 0., 1., 10., 0., 1., 0., 0., -2., 0., 0., 0., 0., 0., 0., 1.,
    ];
    let wide = place(&host, part, "Block:1", turned);
    (ws, [nested, wide])
}

/// Look down from z = 100 at (x, 1).
fn pick(ws: &mut Files, kind: SelectorKind, x: f64) -> Option<String> {
    let line = [[x, 1.0, 100.0], [0.0, 0.0, -1.0]];
    let all = [([0.0, 1000.0], false)];
    ws.pick_active_item(kind, line, &all, [0.1, 0.0]).unwrap()
}

#[test]
fn a_component_is_found_at_its_placed_position() {
    let (mut ws, [nested, wide]) = placed_blocks();
    let body = SelectorKind::Body;
    assert_eq!(
        pick(&mut ws, body, 1.0),
        None,
        "the part is not at its own origin"
    );
    let component = format!("occurrence/{nested}");
    assert_eq!(pick(&mut ws, body, 6.0), Some(component.clone()));
    assert_eq!(
        pick(&mut ws, body, 11.0),
        Some(format!("occurrence/{wide}"))
    );
    let outline = ws.item_outline(&component).unwrap();
    let low = outline
        .iter()
        .flatten()
        .map(|at| at[0])
        .fold(f64::MAX, f64::min);
    assert_eq!((outline.len(), low), (12, 5.0));
}

#[test]
fn the_plane_of_a_face_follows_the_placement() {
    let (mut ws, [nested, wide]) = placed_blocks();
    let face = pick(&mut ws, SelectorKind::Face, 6.0).expect("a face");
    assert!(face.starts_with(&format!("occurrence/{nested}/")), "{face}");
    let [at, normal] = ws.item_plane(&face).unwrap();
    assert_eq!((at[2], normal), (2.0, [0.0, 0.0, 1.0]));
    // The turn puts the face at x = 0 of the part on top, and the block goes down from z = 0.
    let face = pick(&mut ws, SelectorKind::WorkPlane, 11.0).expect("a plane");
    assert!(face.starts_with(&format!("occurrence/{wide}/")), "{face}");
    let [at, normal] = ws.item_plane(&face).unwrap();
    assert!(
        at[2].abs() < 1e-9 && (normal[2] - 1.0).abs() < 1e-9,
        "{at:?} {normal:?}"
    );
}

#[test]
fn an_edge_is_found_within_the_pick_radius_only() {
    let (mut ws, [nested, _]) = placed_blocks();
    let edge = pick(&mut ws, SelectorKind::Edge, 5.05).expect("an edge");
    assert!(edge.starts_with(&format!("occurrence/{nested}/")), "{edge}");
    assert!(edge.contains("/edge:"), "{edge}");
    assert_eq!(ws.item_outline(&edge).unwrap().len(), 1);
    assert_eq!(pick(&mut ws, SelectorKind::Edge, 6.0), None);
}

#[test]
fn an_item_of_another_kind_is_refused_by_name() {
    let (mut ws, [nested, _]) = placed_blocks();
    // The points of an assembly are in its own sketches, and this one has none (#4428).
    let line = [[0.0, 0.0, 9.0], [0.0, 0.0, -1.0]];
    let vertex = ws.pick_active_item(SelectorKind::Vertex, line, &[], [0.1, 0.0]);
    assert_eq!(vertex.unwrap(), None);
    let row = ws.row_item(SelectorKind::Face, &format!("occurrence/{nested}"));
    assert!(row.unwrap_err().to_string().contains("Face"));
    assert!(
        ws.item_plane("body/0")
            .unwrap_err()
            .to_string()
            .contains("body/0")
    );
}

/// The block of the subassembly has a corner at x = 5, y = 0 on its top face (#4378).
#[test]
fn a_corner_of_the_front_face_is_found_within_the_pick_radius_only() {
    let (mut ws, [nested, _]) = placed_blocks();
    let mut corner = |x: f64, y: f64| {
        let line = [[x, y, 100.0], [0.0, 0.0, -1.0]];
        let all = [([0.0, 1000.0], false)];
        ws.pick_face_corner(None, line, &all, [0.1, 0.0]).unwrap()
    };
    let (face, vertex) = corner(5.05, 0.05).expect("a corner");
    assert!(
        face.starts_with(&format!("occurrence/{nested}/")) && face.contains("/face:"),
        "{face}"
    );
    assert!(!vertex.is_empty());
    let (same_face, other) = corner(6.95, 0.05).expect("a corner");
    assert_eq!(same_face, face);
    assert_ne!(other, vertex);
    assert_eq!(corner(6.0, 1.0), None, "the middle of the face");
    assert_eq!(corner(1.0, 1.0), None, "no component is there");
}

/// Two blocks at the same place: the second origin of a joint is on the other one (#4378).
#[test]
fn a_pick_beside_a_component_finds_the_one_at_the_same_place() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = SeqGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "0.171.0");
    let part = create_block_part(&host, "Block", None);
    create_document(&host, "assembly", "Top");
    let blocks = ["Block:1", "Block:2"].map(|name| place(&host, part, name, at_x(0.0)));
    let line = [[0.05, 0.05, 100.0], [0.0, 0.0, -1.0]];
    let all = [([0.0, 1000.0], false)];
    for (index, other) in blocks.into_iter().enumerate() {
        let own = format!("occurrence/{}/", blocks[1 - index]);
        for kind in [SelectorKind::Face, SelectorKind::Edge] {
            let item = ws.pick_item_beside(Some(other), kind, line, &all, [0.1, 0.0]);
            let item = item.unwrap().expect("an item of the other block");
            assert!(item.starts_with(&own), "{item}, expected {own}");
        }
        let corner = ws.pick_face_corner(Some(other), line, &all, [0.1, 0.0]);
        let (face, _) = corner.unwrap().expect("a corner of the other block");
        assert!(face.starts_with(&own), "{face}, expected {own}");
    }
}

/// The turned block shows its side at the top, and it is stretched along that side (#4378).
#[test]
fn a_surface_of_a_component_has_its_place_and_its_keys_in_the_assembly() {
    let (mut ws, [nested, wide]) = placed_blocks();
    let all = [([0.0, 1000.0], false)];
    let mut hit = |x: f64| {
        let line = [[x, 1.0, 100.0], [0.0, 0.0, -1.0]];
        ws.pick_active_surface(line, &all).unwrap()
    };
    assert_eq!(hit(1.0), None, "the part is not at its own origin");
    for (x, component) in [
        (6.0, format!("occurrence/{nested}/")),
        (11.0, format!("occurrence/{wide}/")),
    ] {
        let picked = hit(x).expect("a face");
        assert!((picked.point[0] - x).abs() < 1e-9, "{picked:?}");
        assert!((picked.normal[2] - 1.0).abs() < 1e-9, "{picked:?}");
        assert!(picked.face_key.starts_with(&component), "{picked:?}");
        assert!(picked.body_key.starts_with(&component), "{picked:?}");
    }
    let picked = hit(6.0).expect("a face");
    let face = pick(&mut ws, SelectorKind::Face, 6.0);
    assert_eq!(
        face,
        Some(picked.face_key),
        "the selection has the same text"
    );
}

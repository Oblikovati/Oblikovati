// SPDX-License-Identifier: GPL-2.0-only
//! A component is edited in its assembly on several levels, and Undo goes through the levels (#4438).

use crate::{
    assembly_positioning_host::Bench as MatedCubes,
    host_caller::call,
    mass_rollup_host::{IDENTITY, at_x, create_block_part, create_document, place},
    seq_guids::SeqGuids,
};
use oblikovati_api::{client::Caller, wire::*};
use oblikovati_foundation::DocumentId;
use oblikovati_storage::MemoryDocumentFiles;
use oblikovati_workspace::{Workspace, WorkspaceHost};
use serde_json::{Value, json};

const NEAR: f64 = 1e-9; // tol:test

/// Top has Sub at x = 10 and a loose Block at x = 0; Sub has the same Block at x = 4.
struct Bench {
    ws: Workspace<MemoryDocumentFiles>,
    guids: SeqGuids,
    part: u64,
    sub: u64,
    top: u64,
    leaf_row: u64,
    sub_row: u64,
    loose_row: u64,
}

impl Bench {
    fn new() -> Self {
        let mut ws = Workspace::new(MemoryDocumentFiles::default());
        let mut guids = SeqGuids::default();
        let host = WorkspaceHost::new(&mut ws, &mut guids, "test");
        let part = create_block_part(&host, "Block", None);
        let sub = create_document(&host, "assembly", "Sub");
        let leaf_row = place(&host, part, "Leaf:1", at_x(4.0));
        let top = create_document(&host, "assembly", "Top");
        let sub_row = place(&host, sub, "Sub:1", at_x(10.0));
        let loose_row = place(&host, part, "Loose:1", IDENTITY);
        Self {
            ws,
            guids,
            part,
            sub,
            top,
            leaf_row,
            sub_row,
            loose_row,
        }
    }

    fn call(&mut self, method: &str, arguments: Value) -> Value {
        let host = WorkspaceHost::new(&mut self.ws, &mut self.guids, "test");
        call(&host, method, arguments)
    }

    fn front(&self) -> (u64, usize) {
        let front = self.ws.active_document_id().unwrap().raw();
        (front, self.ws.in_place_depth())
    }

    fn undo(&mut self) -> (u64, usize) {
        self.call(METHOD_TRANSACTION_UNDO, json!({}));
        self.front()
    }

    fn redo(&mut self) -> (u64, usize) {
        self.call(METHOD_TRANSACTION_REDO, json!({}));
        self.front()
    }

    fn enter_leaf(&mut self) {
        let path = [self.sub_row, self.leaf_row];
        self.ws.edit_in_place(&path).unwrap();
        assert_eq!(self.front(), (self.part, 2));
    }

    /// The second block goes from x = 2 to x = 5 in the part.
    fn grow_part(&mut self) {
        let block = json!({"kind": "block", "min": [2, 0, 0], "max": [5, 2, 2]});
        let handle = self.call(METHOD_BREP_CREATE_PRIMITIVE, block)["handle"].clone();
        let feature = json!({"kind": "nonParametricBaseFeature", "args": {"bodyHandle": handle}});
        self.call(METHOD_FEATURES_ADD, feature);
    }

    fn top_volume(&mut self) -> f64 {
        let top = DocumentId::new(self.top).unwrap();
        self.ws.evaluate_assembly(top).unwrap().total_volume()
    }
}

fn x_range(triangles: &[[[f64; 3]; 3]]) -> [f64; 2] {
    let xs = triangles.iter().flatten().map(|point| point[0]);
    xs.fold([f64::MAX, f64::MIN], |[low, high], x| {
        [low.min(x), high.max(x)]
    })
}

fn assert_near<const N: usize>(actual: [f64; N], expected: [f64; N]) {
    let pairs = actual.iter().zip(&expected);
    let largest = pairs.map(|(a, b)| (a - b).abs()).fold(0.0, f64::max);
    assert!(largest < NEAR, "{actual:?}, expected {expected:?}");
}

#[test]
fn a_return_goes_one_level_up_or_to_the_top() {
    let mut bench = Bench::new();
    let (sub, top) = (bench.sub, bench.top);
    assert!(bench.ws.return_to_parent().is_err());
    bench.ws.edit_in_place(&[bench.sub_row]).unwrap();
    assert_eq!(bench.front(), (sub, 1));
    let refused = bench.ws.return_to_top();
    assert!(refused.unwrap_err().to_string().contains("got level 1"));
    bench.ws.edit_in_place(&[bench.leaf_row]).unwrap();
    assert_eq!(bench.front(), (bench.part, 2));
    bench.ws.return_to_parent().unwrap();
    assert_eq!(bench.front(), (sub, 1));
    bench.ws.edit_in_place(&[bench.leaf_row]).unwrap();
    bench.ws.return_to_top().unwrap();
    assert_eq!(bench.front(), (top, 0));
}

#[test]
fn undo_and_redo_go_through_the_levels_and_the_changes_in_order() {
    let mut bench = Bench::new();
    let (part, top) = (bench.part, bench.top);
    bench.enter_leaf();
    bench.grow_part();
    bench.ws.return_to_top().unwrap();
    let grown = bench.top_volume();
    let state = bench.call(METHOD_TRANSACTION_STATE, json!({}));
    assert_eq!(state["nextUndo"], "Return to Top", "{state}");

    assert_eq!(bench.undo(), (part, 2), "the return");
    assert_eq!(bench.undo(), (part, 2), "the new block");
    assert!(bench.top_volume() < grown);
    let state = bench.call(METHOD_TRANSACTION_STATE, json!({}));
    assert_eq!(state["nextUndo"], "Edit In-Place: Leaf:1", "{state}");
    assert_eq!(bench.undo(), (top, 0), "the edit in place");

    assert_eq!(bench.redo(), (part, 2));
    assert_eq!(bench.redo(), (part, 2));
    assert_eq!(bench.redo(), (top, 0));
    assert_eq!(bench.top_volume(), grown);
}

#[test]
fn a_new_change_ends_the_redo_of_a_level() {
    let mut bench = Bench::new();
    let (top, row) = (bench.top, bench.loose_row);
    bench.enter_leaf();
    assert_eq!(bench.undo(), (top, 0));
    bench.call(
        METHOD_ASSEMBLY_SET_VISIBLE,
        json!({"id": row, "visible": false}),
    );
    bench.undo();
    assert_eq!(bench.redo(), (top, 0), "the change of the assembly is next");
    let state = bench.call(METHOD_TRANSACTION_STATE, json!({}));
    assert_eq!(state["canRedo"], false, "{state}");
}

#[test]
fn an_edit_of_the_part_changes_the_top_assembly() {
    let mut bench = Bench::new();
    let before = bench.top_volume();
    bench.enter_leaf();
    bench.grow_part();
    // The part is in the top assembly two times; the new block is 3 x 2 x 2.
    assert_near([bench.top_volume()], [before + 24.0]);
}

/// The second cube stands on the first one, and the edit makes the first one taller.
#[test]
fn a_mate_follows_the_part_that_is_edited_in_place() {
    let mut bench = MatedCubes::open();
    bench.stack(0.0);
    bench.assert_second_at([5.0, 3.0, 1.0]);
    let grounded = bench.cubes[0];
    bench.workspace.edit_in_place(&[grounded]).unwrap();
    let taller = json!({"name": "size", "expression": "25 mm"});
    bench.call(METHOD_PARAMETERS_SET, taller);
    bench.workspace.return_to_parent().unwrap();
    bench.assert_second_at([5.0, 3.0, 2.5]);
    let listed = bench.call(METHOD_ASSEMBLY_CONSTRAINTS_LIST, json!({}));
    assert_eq!(listed["constraints"][0]["health"], "healthy", "{listed}");
    // Undo takes back the return, the size, and the edit in place.
    for _ in 0..3 {
        bench.call(METHOD_TRANSACTION_UNDO, json!({}));
    }
    assert_eq!(bench.workspace.in_place_depth(), 0);
    bench.assert_second_at([5.0, 3.0, 1.0]);
}

#[test]
fn the_view_does_not_move_and_shows_the_other_components() {
    let mut bench = Bench::new();
    let camera = bench.ws.camera().clone();
    bench.enter_leaf();
    let inside = bench.ws.camera().clone();
    let [x, y, z] = camera.eye;
    assert_near(inside.eye, [x - 14.0, y, z]);
    assert_near(inside.up, camera.up);
    let shown = bench.ws.active_display_snapshot().unwrap().unwrap();
    // The loose block fills x = 0 to 2 of the top assembly, and the edited one starts at x = 14.
    assert_near(x_range(&shown.surroundings), [-14.0, -12.0]);

    bench.ws.return_to_top().unwrap();
    assert_near(bench.ws.camera().eye, camera.eye);
    let shown = bench.ws.active_display_snapshot().unwrap().unwrap();
    assert!(shown.surroundings.is_empty());
}

/// The section of the top assembly stays at its place in the picture (#4428).
#[test]
fn the_section_of_the_top_assembly_cuts_the_picture_of_the_edited_component() {
    let mut bench = Bench::new();
    let made = bench.call(METHOD_DESIGN_REPS_CAPTURE, json!({"name": "Cut"}));
    let view = made["representation"]["id"].clone();
    let plane = json!({"origin": [15, 0, 0], "normal": [1, 0, 0]});
    let section = json!({"rep": view, "plane": plane});
    bench.call(METHOD_DESIGN_REPS_ADD_SECTION, section);
    bench.call(METHOD_DESIGN_REPS_ACTIVATE, json!({"id": view}));
    assert_eq!(bench.ws.design_view_sections()[0].origin.x, 15.0);
    bench.enter_leaf();
    // The edited block starts at x = 14 of the top assembly.
    let sections = bench.ws.design_view_sections();
    let (at, normal) = (&sections[0].origin, &sections[0].normal);
    assert_near([at.x, at.y, at.z], [1.0, 0.0, 0.0]);
    assert_near([normal.x, normal.y, normal.z], [1.0, 0.0, 0.0]);
    bench.ws.return_to_top().unwrap();
    assert_eq!(bench.ws.design_view_sections()[0].origin.x, 15.0);
}

#[test]
fn a_document_that_comes_to_the_front_by_itself_is_not_edited_in_place() {
    let mut bench = Bench::new();
    let [part, sub] = [bench.part, bench.sub].map(|id| DocumentId::new(id).unwrap());
    bench.ws.set_active_document(part).unwrap();
    let own_eye = [1.0, 2.0, 30.0];
    bench.ws.camera_mut().eye = own_eye;
    bench
        .ws
        .set_active_document(DocumentId::new(bench.top).unwrap())
        .unwrap();
    bench.enter_leaf();
    bench.ws.set_active_document(sub).unwrap();
    assert_eq!(bench.ws.in_place_depth(), 0);
    bench.ws.set_active_document(part).unwrap();
    assert_eq!(bench.ws.in_place_depth(), 2, "the edit in place waited");
    bench.ws.return_to_top().unwrap();
    bench.ws.set_active_document(part).unwrap();
    assert_eq!(bench.ws.in_place_depth(), 0);
    assert_eq!(bench.ws.camera().eye, own_eye);
}

#[test]
fn a_closed_component_ends_the_edit_in_place() {
    let mut bench = Bench::new();
    bench.enter_leaf();
    bench
        .ws
        .close_document(DocumentId::new(bench.part).unwrap(), true)
        .unwrap();
    assert_eq!(bench.ws.in_place_depth(), 0);
    assert_eq!(bench.ws.in_place_steps(), [None, None]);
}

#[test]
fn a_component_that_cannot_be_edited_is_refused_by_name() {
    let mut bench = Bench::new();
    let grease = json!({"name": "Grease", "transform": IDENTITY});
    let made = bench.call(METHOD_ASSEMBLY_ADD_VIRTUAL, grease);
    let grease = made["occurrence"]["id"].as_u64().unwrap();
    let loose = bench.loose_row;
    bench.call(
        METHOD_ASSEMBLY_SUPPRESS,
        json!({"id": loose, "suppressed": true}),
    );
    let rows: [(&[u64], &str); 4] = [
        (&[], "empty path"),
        (&[99], "component 99"),
        (&[grease], "not a virtual one"),
        (
            &[loose],
            "\"Loose:1\": expected a component that is not suppressed",
        ),
    ];
    for (path, cause) in rows {
        let refused = bench.ws.edit_in_place(path).unwrap_err().to_string();
        assert!(refused.contains(cause), "{refused}");
        assert_eq!(bench.front(), (bench.top, 0));
    }
    bench.call(METHOD_TRANSACTION_BEGIN, json!({"label": "Open work"}));
    let refused = bench.ws.edit_in_place(&[bench.sub_row]).unwrap_err();
    assert!(refused.to_string().contains("Open work"), "{refused}");
}

#[test]
fn an_addin_enters_a_component_and_goes_back() {
    let mut bench = Bench::new();
    let (part, sub, top) = (bench.part, bench.sub, bench.top);
    let (leaf_row, sub_row) = (bench.leaf_row, bench.sub_row);
    let in_top = json!({"assembly": top, "occurrence": sub_row, "name": "Sub:1", "document": sub});
    let in_sub =
        json!({"assembly": sub, "occurrence": leaf_row, "name": "Leaf:1", "document": part});
    let entered = bench.call(METHOD_ASSEMBLY_EDIT_IN_PLACE, json!({"path": [sub_row]}));
    assert_eq!(entered, json!({"levels": [in_top]}));
    let entered = bench.call(METHOD_ASSEMBLY_EDIT_IN_PLACE, json!({"path": [leaf_row]}));
    assert_eq!(entered, json!({"levels": [in_top, in_sub]}));
    assert_eq!(bench.front(), (part, 2));
    let now = bench.call(METHOD_ASSEMBLY_IN_PLACE_STATE, json!({}));
    assert_eq!(now, entered);
    let back = bench.call(METHOD_ASSEMBLY_RETURN_TO_PARENT, json!({}));
    assert_eq!(
        (back, bench.front()),
        (json!({"levels": [in_top]}), (sub, 1))
    );
    let _ = bench.call(METHOD_ASSEMBLY_EDIT_IN_PLACE, json!({"path": [leaf_row]}));
    let back = bench.call(METHOD_ASSEMBLY_RETURN_TO_TOP, json!({}));
    assert_eq!((back, bench.front()), (json!({"levels": []}), (top, 0)));
}

#[test]
fn an_addin_gets_the_reason_when_no_level_is_there() {
    let mut bench = Bench::new();
    let missing = bench.loose_row + 50;
    for (method, request, expected) in [
        (
            METHOD_ASSEMBLY_EDIT_IN_PLACE,
            json!({"path": []}),
            "got an empty path",
        ),
        (
            METHOD_ASSEMBLY_EDIT_IN_PLACE,
            json!({"path": [missing]}),
            "expected a component of assembly",
        ),
        (METHOD_ASSEMBLY_RETURN_TO_PARENT, json!({}), "got level 0"),
        (METHOD_ASSEMBLY_RETURN_TO_TOP, json!({}), "got level 0"),
    ] {
        let host = WorkspaceHost::new(&mut bench.ws, &mut bench.guids, "test");
        let request = serde_json::to_vec(&request).unwrap();
        let refused = host.call(method, &request).unwrap_err().0;
        assert!(refused.contains(expected), "{method}: {refused}");
    }
    let top = bench.top;
    assert_eq!(bench.front(), (top, 0));
}

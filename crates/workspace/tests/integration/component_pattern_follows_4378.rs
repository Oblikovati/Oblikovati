// SPDX-License-Identifier: GPL-2.0-only
//! A component pattern follows a pattern feature of a placed part: a block on each boss (#4378).

use crate::{
    host_caller::call,
    mass_rollup_host::{create_block_part, create_document, place},
    seq_guids::SeqGuids,
};
use oblikovati_api::wire::*;
use oblikovati_command_core::SelectorKind;
use oblikovati_foundation::DocumentId;
use oblikovati_storage::MemoryDocumentFiles;
use oblikovati_workspace::{PatternLayout, Workspace, WorkspaceHost};
use serde_json::{Value, json};

/// The plate is turned by 90 degrees about Z, thus its X direction is the Y direction here.
const PLATE_AT: [f64; 16] = [
    0., -1., 0., 20., 1., 0., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1.,
];

struct Bench {
    workspace: Workspace<MemoryDocumentFiles>,
    guids: SeqGuids,
    part: u64,
    pattern_feature: u64,
    assembly: u64,
    plate: u64,
    block: u64,
}

fn extrude(host: &WorkspaceHost<'_, MemoryDocumentFiles>, corners: Value, args: Value) -> Value {
    let sketch = call(host, METHOD_SKETCH_CREATE, json!({"plane": "xy"}))["sketchIndex"].clone();
    let shape = json!({"sketchIndex": sketch, "kind": "rectangle", "points": corners});
    call(host, METHOD_SKETCH_ADD_ENTITY, shape);
    let mut args = args;
    args["sketchIndex"] = sketch;
    call(
        host,
        METHOD_FEATURES_ADD,
        json!({"kind": "extrude", "args": args}),
    )
}

/// A plate of 12 x 2 x 1 cm with two bosses, 3 cm from each other; returns the pattern of them.
fn plate_part(host: &WorkspaceHost<'_, MemoryDocumentFiles>) -> [u64; 2] {
    let part = create_document(host, "part", "Plate");
    extrude(host, json!([[0, 0], [12, 2]]), json!({"distance": "10 mm"}));
    let on_plate = json!({"distance": "20 mm", "operation": "join"});
    let boss = extrude(host, json!([[0.5, 0.5], [1.5, 1.5]]), on_plate);
    let args =
        json!({"sourceFeatures": [boss["name"]], "countX": 2, "countY": 1, "stepX": [3, 0, 0]});
    let feature = json!({"kind": "patternRectangular", "args": args});
    let pattern = call(host, METHOD_FEATURES_ADD, feature);
    [part, pattern["id"].as_u64().unwrap()]
}

impl Bench {
    fn open() -> Self {
        let mut workspace = Workspace::new(MemoryDocumentFiles::default());
        let mut guids = SeqGuids::default();
        let host = WorkspaceHost::new(&mut workspace, &mut guids, "test");
        let small = create_block_part(&host, "Block", None);
        let [part, pattern_feature] = plate_part(&host);
        let assembly = create_document(&host, "assembly", "Top");
        let plate = place(&host, part, "Plate:1", PLATE_AT);
        let on_boss = [
            1., 0., 0., 18., 0., 1., 0., 0., 0., 0., 1., 2., 0., 0., 0., 1.,
        ];
        let block = place(&host, small, "Block:1", on_boss);
        Self {
            workspace,
            guids,
            part,
            pattern_feature,
            assembly,
            plate,
            block,
        }
    }

    fn id(&self) -> DocumentId {
        DocumentId::new(self.assembly).unwrap()
    }

    fn call(&mut self, method: &str, request: Value) -> Value {
        let host = WorkspaceHost::new(&mut self.workspace, &mut self.guids, "test");
        call(&host, method, request)
    }

    /// Change the part in its own window, and go back to the assembly.
    fn change_part(&mut self, method: &str, request: Value) {
        let (part, assembly) = (self.part, self.assembly);
        self.call(METHOD_DOCUMENTS_ACTIVATE, json!({"id": part}));
        self.call(method, request);
        self.call(METHOD_DOCUMENTS_ACTIVATE, json!({"id": assembly}));
    }

    /// The reference of the first face below z = 9 at (x, y).
    fn face(&mut self, at: [f64; 2]) -> String {
        let line = [[at[0], at[1], 9.0], [0.0, 0.0, -1.0]];
        let all = [([0.0, 1000.0], false)];
        let kind = SelectorKind::Face;
        let picked = self
            .workspace
            .pick_active_item(kind, line, &all, [0.1, 0.0]);
        let item = picked.unwrap().expect("a face");
        item.split(['/', ':']).nth(3).unwrap().to_owned()
    }

    fn follow(&mut self) -> u64 {
        let layout = PatternLayout::Associative {
            component: self.plate,
            feature: self.pattern_feature,
        };
        let (id, block) = (self.id(), self.block);
        self.workspace.add_pattern(id, &[block], &layout).unwrap()
    }

    fn assert_blocks_at(&mut self, expected: &[f64]) {
        let listed = self.call(METHOD_ASSEMBLY_OCCURRENCES, json!({}));
        let listed: OccurrencesResult = serde_json::from_value(listed).unwrap();
        let rows = listed.occurrences.unwrap().into_iter();
        let rows = rows.filter(|row| row.name.starts_with("Block"));
        let places: Vec<_> = rows
            .map(|row| [3, 7, 11].map(|at| row.transform.cells[at]))
            .collect();
        assert_eq!(places.len(), expected.len(), "{places:?}");
        for (place, y) in places.iter().zip(expected) {
            let wrong = [place[0] - 18.0, place[1] - y, place[2] - 2.0];
            assert!(wrong.iter().all(|away| away.abs() < 1e-9), "{places:?}");
        }
    }
}

#[test]
fn a_face_of_each_element_and_of_the_source_names_the_pattern() {
    let mut bench = Bench::open();
    let (id, plate, block) = (bench.id(), bench.plate, bench.block);
    let second = bench.face([19.0, 4.0]);
    let (feature, _) = bench.workspace.part_pattern_at(id, plate, &second).unwrap();
    assert_eq!(feature, bench.pattern_feature);
    let between = bench.face([19.0, 2.5]);
    let refused = bench.workspace.part_pattern_at(id, plate, &between);
    let refused = refused.unwrap_err().to_string();
    assert!(refused.contains("a face of a pattern feature"), "{refused}");
    let refused = bench.workspace.part_pattern_name(id, (block, 1));
    assert!(refused.is_err(), "the block has no pattern");
    let name = bench
        .workspace
        .part_pattern_name(id, (plate, bench.pattern_feature));
    assert!(!name.unwrap().is_empty());
}

#[test]
fn a_component_goes_on_each_element_and_follows_a_new_count() {
    let mut bench = Bench::open();
    let _ = bench.follow();
    bench.assert_blocks_at(&[0.0, 3.0]);
    let feature = bench.pattern_feature;
    let more = json!({"id": feature, "scalars": [{"index": 1, "value": "4"}]});
    bench.change_part(METHOD_FEATURES_EDIT, more);
    bench.assert_blocks_at(&[0.0, 3.0, 6.0, 9.0]);
    let sizes = json!([{"index": 0, "value": "5"}, {"index": 1, "value": "2"}]);
    let wider = json!({"id": feature, "scalars": sizes});
    bench.change_part(METHOD_FEATURES_EDIT, wider);
    bench.assert_blocks_at(&[0.0, 5.0]);
}

#[test]
fn a_lost_part_pattern_keeps_the_components_and_tells_the_reason() {
    let mut bench = Bench::open();
    let id = bench.follow();
    let feature = bench.pattern_feature;
    bench.change_part(METHOD_FEATURES_DELETE, json!({"id": feature}));
    bench.assert_blocks_at(&[0.0, 3.0]);
    let records = bench.workspace.pattern_records();
    assert_eq!(records[0].id, id);
    assert!(
        records[0].lost.contains(&feature.to_string()),
        "{records:?}"
    );
}

#[test]
fn a_component_cannot_follow_a_pattern_on_itself() {
    let mut bench = Bench::open();
    let (id, plate) = (bench.id(), bench.plate);
    let layout = PatternLayout::Associative {
        component: plate,
        feature: bench.pattern_feature,
    };
    let refused = bench.workspace.add_pattern(id, &[plate], &layout);
    let refused = refused.unwrap_err().to_string();
    assert!(
        refused.contains(&format!("got component {plate}")),
        "{refused}"
    );
    assert!(bench.workspace.pattern_records().is_empty());
}

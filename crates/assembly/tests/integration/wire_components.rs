// SPDX-License-Identifier: GPL-2.0-only
//! Wire requests that change, copy, and mirror components, and the bill of materials.
use crate::wire_fixture::{WireAssembly, at, position};
use oblikovati_api::{
    types::{BOM_DEFAULT, BOM_NORMAL, BOM_PURCHASED},
    wire::*,
};
use serde_json::json;

fn virtual_component(name: &str, number: &str, structure: &str) -> AddVirtualArgs {
    AddVirtualArgs {
        name: name.into(),
        part_number: number.into(),
        structure: structure.into(),
        transform: at(0.0, 0.0, 0.0),
    }
}

fn rows(assembly: &mut WireAssembly) -> Vec<(i64, String, i64)> {
    let view: BOMViewResult =
        assembly.call(METHOD_ASSEMBLY_BOM_VIEW, json!({"view": "structured"}));
    let rows = view.rows.unwrap().into_iter();
    rows.map(|row| (row.item_number, row.part_number, row.quantity))
        .collect()
}

#[test]
fn a_copy_has_the_placement_of_its_source_and_a_free_name() {
    let mut assembly = WireAssembly::with_bolts(&[[1.0, 2.0, 3.0], [4.0, 0.0, 0.0]]);
    let copies: NewOccurrencesResult =
        assembly.call(METHOD_ASSEMBLY_COPY, json!({"sources": [1, 1]}));
    let copies = copies.created.unwrap();
    let names: Vec<_> = copies.iter().map(|copy| copy.name.as_str()).collect();
    assert_eq!(names, ["Bolt:3", "Bolt:4"]);
    assert!(copies.iter().all(|copy| position(copy) == [1.0, 2.0, 3.0]));
    assert_eq!(assembly.components().len(), 4);
}

#[test]
fn a_copy_takes_a_suffix_before_its_instance_number() {
    let mut assembly = WireAssembly::with_bolts(&[[0.0; 3], [4.0, 0.0, 0.0]]);
    let mut names = |sources: [u64; 2]| -> Vec<String> {
        let request = json!({"sources": sources, "nameSuffix": "_CPY"});
        let copies: NewOccurrencesResult = assembly.call(METHOD_ASSEMBLY_COPY, request);
        let rows = copies.created.unwrap().into_iter();
        rows.map(|copy| copy.name).collect()
    };
    assert_eq!(names([1, 2]), ["Bolt_CPY:1", "Bolt_CPY:2"]);
    assert_eq!(names([2, 1]), ["Bolt_CPY:3", "Bolt_CPY:4"]);
}

#[test]
fn a_copy_takes_only_the_relationships_between_its_sources() {
    let mut assembly = WireAssembly::with_bolts(&[[0.0; 3], [4.0, 0.0, 0.0], [8.0, 0.0, 0.0]]);
    let on = |occurrence: u64| json!({"occurrence": occurrence, "entity": "XY Plane"});
    for other in [2, 3] {
        let mate = json!({"a": on(1), "b": on(other), "offset": other});
        let _: ConstraintResult = assembly.call(METHOD_ASSEMBLY_CONSTRAINTS_ADD_FLUSH, mate);
    }
    let mut copied = |with: bool| -> Vec<(u64, u64, f64)> {
        let request = json!({"sources": [1, 2], "copyRelationships": with});
        let _: NewOccurrencesResult = assembly.call(METHOD_ASSEMBLY_COPY, request);
        let all: ConstraintsResult = assembly.call(METHOD_ASSEMBLY_CONSTRAINTS_LIST, json!({}));
        let rows = all.constraints.unwrap().into_iter().skip(2);
        rows.map(|row| (row.a.occurrence, row.b.occurrence, row.value))
            .collect()
    };
    assert_eq!(copied(false), []);
    assert_eq!(copied(true), [(6, 7, 2.0)]);
}

#[test]
fn a_mirror_reflects_the_placement_about_the_plane() {
    let mut assembly = WireAssembly::with_bolts(&[[2.0, 1.0, 0.0]]);
    let plane = json!({"sources": [1], "origin": [5, 0, 0], "normal": [2, 0, 0]});
    let mirrored: NewOccurrencesResult = assembly.call(METHOD_ASSEMBLY_MIRROR, &plane);
    let mirrored = &mirrored.created.unwrap()[0];
    assert_eq!(position(mirrored), [8.0, 1.0, 0.0]);
    let diagonal = [0, 5, 10].map(|cell| mirrored.transform.cells[cell]);
    assert_eq!(diagonal, [-1.0, 1.0, 1.0]);
    assert_eq!(position(&assembly.component(1)), [2.0, 1.0, 0.0]);
}

#[test]
fn a_replication_needs_known_sources_and_a_direction() {
    let mut assembly = WireAssembly::with_bolts(&[[0.0; 3]]);
    let flat = json!({"sources": [1], "origin": [0, 0, 0], "normal": [0, 0, 0]});
    let refused = assembly.refusal(METHOD_ASSEMBLY_MIRROR, flat);
    assert!(refused.contains("non-zero direction vector"), "{refused}");
    let none = json!({"sources": [], "origin": [0, 0, 0], "normal": [1, 0, 0]});
    let refused = assembly.refusal(METHOD_ASSEMBLY_MIRROR, none);
    assert!(refused.contains("at least one source"), "{refused}");
    let refused = assembly.refusal(METHOD_ASSEMBLY_COPY, json!({"sources": [1, 77]}));
    assert!(refused.contains("77"), "{refused}");
}

#[test]
fn a_state_request_changes_only_the_flags_that_it_names() {
    let mut assembly = WireAssembly::with_bolts(&[[0.0; 3]]);
    let request = json!({"id": 1, "opacity": 0.25, "enabled": false, "contactSet": true});
    let changed: OccurrenceResult = assembly.call(METHOD_ASSEMBLY_SET_OCCURRENCE_STATE, request);
    let changed = changed.occurrence;
    assert_eq!((changed.opacity, changed.enabled), (0.25, false));
    assert!(changed.contact_set && !changed.transparent && !changed.excluded);
    let request = json!({"id": 1, "transparent": true, "excluded": true, "reference": true});
    let _: OccurrenceResult = assembly.call(METHOD_ASSEMBLY_SET_OCCURRENCE_STATE, request);
    let last = assembly.component(1);
    assert!(last.transparent && last.excluded && last.reference);
    assert_eq!((last.opacity, last.enabled), (0.25, false), "no change");
    let request = json!({"id": 1, "opacity": 1.5, "enabled": true});
    let refused = assembly.refusal(METHOD_ASSEMBLY_SET_OCCURRENCE_STATE, request);
    assert!(refused.contains("[0.0, 1.0], got 1.5"), "{refused}");
}

#[test]
fn a_component_can_be_hidden_and_flexible() {
    let mut assembly = WireAssembly::with_bolts(&[[0.0; 3]]);
    let hide = json!({"id": 1, "visible": false});
    let _: OccurrenceResult = assembly.call(METHOD_ASSEMBLY_SET_VISIBLE, hide);
    let flexible = json!({"id": 1, "flexible": true});
    let _: OccurrenceResult = assembly.call(METHOD_ASSEMBLY_SET_FLEXIBLE, flexible);
    let component = assembly.component(1);
    assert!(!component.visible && component.flexible);
}

#[test]
fn the_options_decide_if_the_first_component_is_grounded() {
    let mut assembly = WireAssembly::with_bolts(&[]);
    let current: AssemblyOptionsResult = assembly.call(METHOD_ASSEMBLY_OPTIONS_GET, json!({}));
    let mut options = current.options;
    options.place_and_ground_first_component_at_origin = true;
    options.section_all_parts = true;
    let request = SetAssemblyOptionsArgs {
        options: options.clone(),
    };
    let _: AssemblyOptionsResult = assembly.call(METHOD_ASSEMBLY_OPTIONS_SET, request);
    let stored: AssemblyOptionsResult = assembly.call(METHOD_ASSEMBLY_OPTIONS_GET, json!({}));
    assert_eq!(stored.options, options);
    for name in ["A:1", "B:1"] {
        let placement = at(0.0, 0.0, 0.0).cells.to_vec();
        assembly
            .document
            .place_occurrence(name, "a.opd", placement)
            .unwrap();
    }
    let grounded: Vec<_> = assembly.components().iter().map(|c| c.grounded).collect();
    assert_eq!(grounded, [true, false]);
}

#[test]
fn a_virtual_component_needs_a_name_and_a_known_structure() {
    let mut assembly = WireAssembly::with_bolts(&[]);
    let glue = virtual_component(" Glue ", "G-7", "Purchased");
    let added: OccurrenceResult = assembly.call(METHOD_ASSEMBLY_ADD_VIRTUAL, glue);
    let added = added.occurrence;
    assert_eq!((added.name.as_str(), added.virtual_), ("Glue", true));
    assert_eq!(added.part_number, "G-7");
    let unnamed = virtual_component("  ", "", "");
    let refused = assembly.refusal(METHOD_ASSEMBLY_ADD_VIRTUAL, unnamed);
    assert!(refused.contains("non-empty string"), "{refused}");
    let unknown = virtual_component("Oil", "", "liquid");
    let refused = assembly.refusal(METHOD_ASSEMBLY_ADD_VIRTUAL, unknown);
    assert!(refused.contains("\"liquid\""), "{refused}");
}

#[test]
fn the_bill_of_materials_counts_equal_components_and_omits_the_excluded() {
    let mut assembly = WireAssembly::with_bolts(&[[0.0; 3]; 5]);
    let glue = virtual_component("Glue", "G-7", "purchased");
    let _: OccurrenceResult = assembly.call(METHOD_ASSEMBLY_ADD_VIRTUAL, glue);
    let suppress = json!({"id": 2, "suppressed": true});
    let _: OccurrenceResult = assembly.call(METHOD_ASSEMBLY_SUPPRESS, suppress);
    let exclude = json!({"id": 3, "excluded": true});
    let _: OccurrenceResult = assembly.call(METHOD_ASSEMBLY_SET_OCCURRENCE_STATE, exclude);
    let expected = [(1, "Bolt".to_owned(), 3), (2, "G-7".to_owned(), 1)];
    assert_eq!(rows(&mut assembly), expected);
    let reference = json!({"occurrence": 4, "structure": "reference"});
    let _: SetBOMStructureResult = assembly.call(METHOD_ASSEMBLY_SET_BOM_STRUCTURE, reference);
    assert_eq!(rows(&mut assembly)[0].2, 2);
}

#[test]
fn a_component_with_another_structure_has_its_own_row() {
    let mut assembly = WireAssembly::with_bolts(&[[0.0; 3]; 2]);
    let set = |structure| json!({"occurrence": 2, "structure": structure});
    let bought: SetBOMStructureResult =
        assembly.call(METHOD_ASSEMBLY_SET_BOM_STRUCTURE, set("Purchased"));
    assert_eq!(bought.structure, BOM_PURCHASED);
    let view = json!({"view": "partsOnly"});
    let view: BOMViewResult = assembly.call(METHOD_ASSEMBLY_BOM_VIEW, view);
    let structures: Vec<_> = view
        .rows
        .unwrap()
        .into_iter()
        .map(|r| r.structure)
        .collect();
    assert_eq!(structures, [BOM_NORMAL, BOM_PURCHASED]);
    let reset: SetBOMStructureResult =
        assembly.call(METHOD_ASSEMBLY_SET_BOM_STRUCTURE, set("default"));
    assert_eq!(reset.structure, BOM_DEFAULT);
    assert_eq!(rows(&mut assembly), [(1, "Bolt".to_owned(), 2)]);
    let refused = assembly.refusal(METHOD_ASSEMBLY_BOM_VIEW, json!({"view": "tree"}));
    assert!(
        refused.contains("structured|partsOnly, got \"tree\""),
        "{refused}"
    );
}

#[test]
fn an_exported_cell_with_a_separator_stays_one_cell() {
    let mut assembly = WireAssembly::with_bolts(&[[0.0; 3]]);
    let glue = virtual_component("Glue", "G,7 \"fast\"", "");
    let _: OccurrenceResult = assembly.call(METHOD_ASSEMBLY_ADD_VIRTUAL, glue);
    let request = json!({"view": "structured", "columns": ["Vendor, city"]});
    let export: BOMExportResult = assembly.call(METHOD_ASSEMBLY_BOM_EXPORT, request);
    let expected = [
        "Item,Part Number,Description,Qty,Structure,\"Vendor, city\"",
        "1,Bolt,,1,normal,",
        "2,\"G,7 \"\"fast\"\"\",,1,normal,",
    ];
    assert_eq!(export.csv.lines().collect::<Vec<_>>(), expected);
}

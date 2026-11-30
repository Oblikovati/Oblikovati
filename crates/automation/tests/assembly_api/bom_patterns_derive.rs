// SPDX-License-Identifier: GPL-2.0-only
//! Integration tests for assembly BOM, patterns, replication, and derive/shrinkwrap APIs.

use super::{SilentFactory, assembly_fixture, identity, rpc, rpc_empty, translated};
use oblikovati_api::{
    types::{BOM_PARTS_ONLY, BOM_PURCHASED, BOM_STRUCTURED, ENVELOPE_PER_PART, REMOVE_SMALL_PARTS},
    wire::*,
};
use oblikovati_automation::FileHost;

#[test]
fn bom_patterns_replication_and_derive_workflows() {
    let (mut files, mut guids, asm_id, part_a, part_b) = assembly_fixture();
    let mut factory = SilentFactory;
    let host = FileHost::new(&mut files, &mut guids, "test").with_observer_factory(&mut factory);

    let occ_a: OccurrenceResult = rpc(
        &host,
        METHOD_ASSEMBLY_PLACE,
        &PlaceOccurrenceArgs {
            document: part_a,
            name: "PartA:1".into(),
            transform: translated(5.0, 0.0, 0.0),
        },
    );
    let occ_b: OccurrenceResult = rpc(
        &host,
        METHOD_ASSEMBLY_PLACE,
        &PlaceOccurrenceArgs {
            document: part_b,
            name: "PartB:1".into(),
            transform: translated(0.0, 5.0, 0.0),
        },
    );

    let bom_set: SetBOMStructureResult = rpc(
        &host,
        METHOD_ASSEMBLY_SET_BOM_STRUCTURE,
        &SetBOMStructureArgs {
            occurrence: occ_b.occurrence.id,
            structure: BOM_PURCHASED,
        },
    );
    assert_eq!(bom_set.structure, BOM_PURCHASED);
    let structured: BOMViewResult = rpc(
        &host,
        METHOD_ASSEMBLY_BOM_VIEW,
        &BOMViewArgs {
            view: BOM_STRUCTURED,
        },
    );
    assert_eq!(structured.rows.as_ref().map(Vec::len), Some(2));
    let parts_only: BOMViewResult = rpc(
        &host,
        METHOD_ASSEMBLY_BOM_VIEW,
        &BOMViewArgs {
            view: BOM_PARTS_ONLY,
        },
    );
    assert_eq!(parts_only.rows.as_ref().map(Vec::len), Some(2));
    let exported: BOMExportResult = rpc(
        &host,
        METHOD_ASSEMBLY_BOM_EXPORT,
        &BOMExportArgs {
            view: BOM_PARTS_ONLY,
            columns: Some(vec!["Material".into()]),
        },
    );
    assert!(
        exported
            .csv
            .starts_with("Item,Part Number,Description,Qty,Structure,Material\n")
    );

    let pat: CreatePatternResult = rpc(
        &host,
        METHOD_ASSEMBLY_PATTERN_CREATE,
        &CreatePatternArgs {
            seed: occ_a.occurrence.id,
            kind: "rectangular".into(),
            origin: [0.0; 3],
            axis: [0.0; 3],
            angle: 0.0,
            count: 0,
            direction1: [1.0, 0.0, 0.0],
            spacing1: 10.0,
            count1: 2,
            direction2: [0.0, 1.0, 0.0],
            spacing2: 10.0,
            count2: 2,
        },
    );
    assert_eq!(pat.created.as_ref().map(Vec::len), Some(3));
    let listed: PatternListResult = rpc_empty(&host, METHOD_ASSEMBLY_PATTERN_LIST);
    assert_eq!(listed.patterns.as_ref().map(Vec::len), Some(1));
    let elem_sup: PatternInfo = rpc(
        &host,
        METHOD_ASSEMBLY_PATTERN_ELEMENT_SUPPRESS,
        &SetPatternElementSuppressedArgs {
            pattern: pat.pattern.id,
            element: 1,
            suppressed: true,
        },
    );
    assert_eq!(elem_sup.suppression, "some");
    let all_sup: PatternInfo = rpc(
        &host,
        METHOD_ASSEMBLY_PATTERN_SET_SUPPRESSED,
        &SetPatternSuppressedArgs {
            pattern: pat.pattern.id,
            suppressed: true,
        },
    );
    assert_eq!(all_sup.suppression, "all");
    let repos: PatternInfo = rpc(
        &host,
        METHOD_ASSEMBLY_PATTERN_ELEMENT_REPOSITION,
        &RepositionPatternElementArgs {
            pattern: pat.pattern.id,
            element: 2,
            transform: translated(42.0, 0.0, 0.0),
        },
    );
    assert!(repos.elements.as_ref().expect("elems")[2].repositioned);
    let deleted: DeletePatternResult = rpc(
        &host,
        METHOD_ASSEMBLY_PATTERN_DELETE,
        &DeletePatternArgs {
            pattern: pat.pattern.id,
        },
    );
    assert_eq!(deleted.deleted, pat.pattern.id);

    let copied: NewOccurrencesResult = rpc(
        &host,
        METHOD_ASSEMBLY_COPY,
        &CopyComponentsArgs {
            sources: Some(vec![occ_a.occurrence.id]),
        },
    );
    assert_eq!(copied.created.as_ref().map(Vec::len), Some(1));
    let mirrored: NewOccurrencesResult = rpc(
        &host,
        METHOD_ASSEMBLY_MIRROR,
        &MirrorComponentsArgs {
            sources: Some(vec![occ_a.occurrence.id]),
            origin: [0.0; 3],
            normal: [1.0, 0.0, 0.0],
        },
    );
    assert_eq!(mirrored.created.as_ref().map(Vec::len), Some(1));
    let mirrored_part: NewOccurrencesResult = rpc(
        &host,
        METHOD_ASSEMBLY_MIRROR_INTO_PART,
        &MirrorIntoPartArgs {
            sources: Some(vec![occ_a.occurrence.id]),
            origin: [0.0; 3],
            normal: [1.0, 0.0, 0.0],
        },
    );
    assert_eq!(mirrored_part.created.as_ref().map(Vec::len), Some(1));
    let sub: OccurrenceResult = rpc(
        &host,
        METHOD_ASSEMBLY_SUBSTITUTE,
        &SubstituteComponentsArgs {
            sources: Some(vec![occ_b.occurrence.id]),
            document: part_a,
            name: "SubPart:1".into(),
            transform: identity(),
        },
    );
    assert!(sub.occurrence.substitute);

    let _: DocumentInfo = rpc(
        &host,
        METHOD_DOCUMENTS_ACTIVATE,
        &ActivateDocumentArgs { id: part_b },
    );
    let derived: FeatureDetailResult = rpc(
        &host,
        METHOD_ASSEMBLY_DERIVE_CREATE,
        &DeriveCreateArgs { source: asm_id },
    );
    let fid = derived.feature.feature_info.id;
    let status: DeriveStatusResult = rpc(
        &host,
        METHOD_ASSEMBLY_DERIVE_STATUS,
        &DeriveStatusArgs { id: fid },
    );
    assert!(status.linked && !status.out_of_date);
    let updated: DeriveStatusResult = rpc(
        &host,
        METHOD_ASSEMBLY_DERIVE_UPDATE,
        &DeriveStatusArgs { id: fid },
    );
    assert!(!updated.out_of_date);
    let _: FeatureDetailResult = rpc(
        &host,
        METHOD_ASSEMBLY_DERIVE_BREAK_LINK,
        &DeriveBreakLinkArgs { id: fid },
    );
    let broken: DeriveStatusResult = rpc(
        &host,
        METHOD_ASSEMBLY_DERIVE_STATUS,
        &DeriveStatusArgs { id: fid },
    );
    assert!(!broken.linked);
    let shrink: FeatureDetailResult = rpc(
        &host,
        METHOD_ASSEMBLY_SHRINKWRAP_CREATE,
        &ShrinkwrapCreateArgs {
            source: asm_id,
            remove_style: REMOVE_SMALL_PARTS,
            min_part_volume: 1.0,
            envelope_style: ENVELOPE_PER_PART,
            patch_holes: true,
            max_hole_diameter: 2.0,
        },
    );
    assert_eq!(shrink.feature.feature_info.kind, "derived");
}

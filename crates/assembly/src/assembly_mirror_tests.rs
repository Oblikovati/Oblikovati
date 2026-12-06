// SPDX-License-Identifier: GPL-2.0-only
use super::*;

fn sample_tokens() -> MirrorFileNameTokens<'static> {
    MirrorFileNameTokens {
        assembly_name: "RigidAssembly",
        project_name: "Default",
        source_file_name: "extrusion-rect-8mm",
        year: 2026,
        month: 11,
        day: 29,
        unique_number: 1,
    }
}

#[test]
fn default_rule_appends_mir_suffix_and_extension() {
    let name =
        evaluate_file_name_rule(DEFAULT_MIRROR_FILE_NAME_RULE, &sample_tokens(), "opd").unwrap();
    assert_eq!(name, "extrusion-rect-8mm_MIR.opd");
}

#[test]
fn empty_rule_is_rejected() {
    let err = evaluate_file_name_rule("   ", &sample_tokens(), "opd").unwrap_err();
    assert!(err.contains("non-empty"), "{err}");
}

#[test]
fn all_tokens_expand_cleanly() {
    let name = evaluate_file_name_rule(
        "<Assembly Name>-<Project Name>-<Year><Month><Day>-<Unique Number>",
        &sample_tokens(),
        "oad",
    )
    .unwrap();
    assert_eq!(name, "RigidAssembly-Default-20261129-001.oad");
}

#[test]
fn yz_mirror_transform_reflects_x_coordinate() {
    let src = Matrix {
        cells: [
            1., 0., 0., 6., 0., 1., 0., 2., 0., 0., 1., 3., 0., 0., 0., 1.,
        ],
    };
    let mirrored = mirror_transform(&src, AssemblyMirrorPlane::Yz, false);
    assert_eq!(mirrored.cells[0], -1.0);
    assert_eq!(mirrored.cells[3], -6.0);
    assert_eq!(mirrored.cells[7], 2.0);

    let reused = mirror_transform(&src, AssemblyMirrorPlane::Yz, true);
    assert_eq!(reused.cells[0], 1.0);
    assert_eq!(reused.cells[3], -6.0);
    assert_eq!(reused.cells[7], 2.0);
}

#[test]
fn next_occurrence_name_increments_existing_suffixes() {
    let existing = ["LayoutComponent:1", "LayoutComponent:2"];
    assert_eq!(
        next_occurrence_name(&existing, "LayoutComponent:2"),
        "LayoutComponent:3"
    );
    assert_eq!(
        next_occurrence_name(&existing, "extrusion-rect-8mm_MIR"),
        "extrusion-rect-8mm_MIR:1"
    );
}

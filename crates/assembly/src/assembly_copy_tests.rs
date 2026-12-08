// SPDX-License-Identifier: GPL-2.0-only
use super::*;

fn row(occ: &str, stem: &str, status: CopyComponentStatus) -> CopyComponentNamingRow {
    CopyComponentNamingRow {
        occurrence_name: occ.into(),
        source_stem: stem.into(),
        status,
        output_base_name: String::new(),
        display_name: String::new(),
    }
}

#[test]
fn default_rules_append_cpy_and_mirror_display_name() {
    let mut rows = vec![row(
        "Component:1",
        "extrusion-rect-8mm",
        CopyComponentStatus::Copy,
    )];
    let inc = apply_naming_rules(&mut rows, DEFAULT_FILE_NAME_RULE, DEFAULT_DISPLAY_NAME_RULE);
    assert!(inc);
    assert_eq!(rows[0].output_base_name, "extrusion-rect-8mm_CPY");
    assert_eq!(rows[0].display_name, "extrusion-rect-8mm_CPY");
}

#[test]
fn literal_rule_disambiguates_two_copy_rows_and_disables_increment() {
    let mut rows = vec![
        row("Component:1", "part-a", CopyComponentStatus::Copy),
        row("Component:2", "part-b", CopyComponentStatus::Copy),
    ];
    let inc = apply_naming_rules(&mut rows, "SharedCopy", DEFAULT_DISPLAY_NAME_RULE);
    assert!(!inc);
    assert_eq!(rows[0].output_base_name, "SharedCopy");
    assert_eq!(rows[0].display_name, "SharedCopy");
    assert_eq!(rows[1].output_base_name, "SharedCopy1");
    assert_eq!(rows[1].display_name, "SharedCopy1");
}

#[test]
fn independent_display_name_preserves_output_file_base() {
    let mut rows = vec![row("Component:1", "part-a", CopyComponentStatus::Copy)];
    let _ = apply_naming_rules(&mut rows, "Demo_Copy", "Display Demo");
    assert_eq!(rows[0].output_base_name, "Demo_Copy");
    assert_eq!(rows[0].display_name, "Display Demo");
}

#[test]
fn reuse_and_exclude_rows_have_no_new_file_name() {
    let mut rows = vec![
        row("Component:1", "part-a", CopyComponentStatus::Reuse),
        row("Component:2", "part-b", CopyComponentStatus::Exclude),
    ];
    let _ = apply_naming_rules(&mut rows, DEFAULT_FILE_NAME_RULE, DEFAULT_DISPLAY_NAME_RULE);
    assert!(rows[0].output_base_name.is_empty());
    assert!(rows[1].output_base_name.is_empty());
}

#[test]
fn next_numbered_occurrence_increments_past_existing() {
    assert_eq!(
        next_numbered_occurrence_name(&["Component:1", "Component:2"], "Component:1"),
        "Component:3"
    );
    assert_eq!(
        next_numbered_occurrence_name(&["Component:1"], "part_CPY"),
        "part_CPY:1"
    );
}

#[test]
fn assembly_copy_name_appends_cpy() {
    assert_eq!(proposed_assembly_copy_name("assembly.oad"), "assembly_CPY");
    assert_eq!(
        proposed_assembly_copy_name("Curved constraint fixture"),
        "Curved constraint fixture_CPY"
    );
}

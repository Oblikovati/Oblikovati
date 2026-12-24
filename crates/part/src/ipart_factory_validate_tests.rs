// SPDX-License-Identifier: GPL-2.0-only
use super::*;

const D0: IpartColumnKind = IpartColumnKind::Parameter { parameter_id: 3 };
const FILLET: IpartColumnKind = IpartColumnKind::Suppression { feature_id: 2 };

#[test]
fn insert_row_copies_values_and_generates_sequential_names() {
    let mut factory = IpartFactory::new_for_document("Part9.opd");
    assert!(factory.add_column(D0, "d0", "8 mm"));
    assert!(factory.add_column(FILLET, "Fillet1", IPART_COMPUTE));
    let second = factory.insert_row(Some(1));
    assert_eq!(second, 2);
    assert_eq!(factory.members.len(), 2);
    assert_eq!(factory.members[0].member_name, "Part9-01");
    assert_eq!(factory.members[1].member_name, "Part9-02");
    assert_eq!(
        factory.members[1].values.get("param:3").map(String::as_str),
        Some("8 mm")
    );
    assert_eq!(
        factory.members[1]
            .values
            .get("suppress:2")
            .map(String::as_str),
        Some("Compute")
    );
    factory.members[1]
        .values
        .insert("suppress:2".into(), IPART_SUPPRESS.into());
    assert!(!factory.suppressed(2, false));
    factory.activate(2).unwrap();
    assert!(factory.suppressed(2, false));
    factory.validate().unwrap();
}

#[test]
fn rename_other_column_preserves_existing_row_values() {
    let mut factory = IpartFactory::new_for_document("Part9");
    factory.insert_row(Some(1));
    let col_id = factory.add_other_column();
    assert_eq!(factory.columns[0].header, "New Item0");
    assert_eq!(
        factory.members[0].values.get(&col_id).map(String::as_str),
        Some("New Item0")
    );
    assert!(factory.rename_other_column(&col_id, "CaptureCode"));
    assert_eq!(factory.columns[0].header, "CaptureCode");
    assert_eq!(
        factory.members[0].values.get(&col_id).map(String::as_str),
        Some("New Item0")
    );
    assert_eq!(
        factory.members[1].values.get(&col_id).map(String::as_str),
        Some("New Item0")
    );
}

#[test]
fn edit_scope_defaults_to_factory_and_switches_cleanly() {
    let mut factory = IpartFactory::new_for_document("Part9");
    assert_eq!(factory.edit_scope, IpartEditScope::Factory);
    assert_eq!(factory.edit_scope.label(), "Edit Factory Scope");

    factory.set_edit_scope(IpartEditScope::Member);
    assert_eq!(factory.edit_scope, IpartEditScope::Member);
    assert_eq!(factory.edit_scope.label(), "Edit Member Scope");

    factory.set_edit_scope(IpartEditScope::Factory);
    assert_eq!(factory.edit_scope, IpartEditScope::Factory);
    assert_eq!(factory.edit_scope.label(), "Edit Factory Scope");
    factory.validate().unwrap();
}

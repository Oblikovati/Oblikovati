// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::ipart_factory::{IPART_COMPUTE, IPART_SUPPRESS, IpartColumnKind};
use oblikovati_api::types::DOCUMENT_DRAWING;

#[test]
fn ipart_factory_round_trips_through_native_yaml() {
    let package = DocumentPackage::empty(DOCUMENT_PART, "Part9");
    assert!(package.restore_ipart_factory().unwrap().is_none());

    let mut factory = IpartFactory::new_for_document("Part9");
    factory.add_column(IpartColumnKind::Parameter { parameter_id: 3 }, "d0", "8 mm");
    let fillet = IpartColumnKind::Suppression { feature_id: 2 };
    factory.add_column(fillet, "Fillet1", IPART_COMPUTE);
    let category = IpartColumnKind::Property {
        set: "Summary Information".into(),
        name: "Category".into(),
    };
    factory.add_column(category, "Category", "");
    let other_id = factory.add_other_column();
    factory.rename_other_column(&other_id, "CaptureCode");
    factory.insert_row(Some(1));
    factory.members[1]
        .values
        .insert("suppress:2".into(), IPART_SUPPRESS.into());
    factory.activate(2).unwrap();
    factory.set_edit_scope(crate::ipart_factory::IpartEditScope::Member);

    let encoded = package
        .with_ipart_factory(Some(&factory))
        .unwrap()
        .encode()
        .unwrap();
    let decoded = DocumentPackage::decode(&encoded).unwrap();
    let restored = decoded.restore_ipart_factory().unwrap().unwrap();
    assert_eq!(restored, factory);
    assert_eq!(
        restored.edit_scope,
        crate::ipart_factory::IpartEditScope::Member
    );
    super::validation::validate_root(decoded.root()).unwrap();
}

#[test]
fn non_part_document_refuses_ipart_factory() {
    let drawing = DocumentPackage::empty(DOCUMENT_DRAWING, "Drawing");
    let factory = IpartFactory::new_for_document("Drawing");
    assert!(drawing.with_ipart_factory(Some(&factory)).is_err());
}

#[test]
fn a_saved_part_document_keeps_its_ipart_factory() {
    let id = oblikovati_foundation::DocumentId::new(1).unwrap();
    let mut doc = crate::PartDocument::new(id, "MetadataPart");
    doc.set_ipart_factory(Some(IpartFactory::new_for_document("MetadataPart")));
    let saved = crate::PartCodec::save_opd(&doc).unwrap();
    let reloaded = crate::PartCodec::load_opd(&saved).unwrap();
    assert_eq!(reloaded.ipart_factory(), doc.ipart_factory());
}

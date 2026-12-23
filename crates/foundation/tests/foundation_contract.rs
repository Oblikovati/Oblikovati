// SPDX-License-Identifier: GPL-2.0-only
//! Tier-2 black-box integration tests for the `oblikovati-foundation` public facade.
#![allow(unused_crate_dependencies)]

#[path = "foundation_contract/attachments.rs"]
mod attachments;
#[path = "foundation_contract/attributes.rs"]
mod attributes;
#[path = "foundation_contract/file_identity.rs"]
mod file_identity;
#[path = "foundation_contract/identity.rs"]
mod identity;
#[path = "foundation_contract/identity_index.rs"]
mod identity_index;
#[path = "foundation_contract/identity_record.rs"]
mod identity_record;
#[path = "foundation_contract/interests.rs"]
mod interests;
#[path = "foundation_contract/quantity.rs"]
mod quantity;
#[path = "foundation_contract/reference_envelope.rs"]
mod reference_envelope;
#[path = "foundation_contract/semantic_references.rs"]
mod semantic_references;
#[path = "foundation_contract/unit_precision.rs"]
mod unit_precision;
#[path = "foundation_contract/units.rs"]
mod units;

use oblikovati_api::types::VariantValue;
use oblikovati_foundation::{
    BodyKey, DESIGN_TRACKING, DOCUMENT_SUMMARY, Defect, DerivedReferenceName, Diagnostic,
    Dimension, Document, DocumentBase, DocumentGuid, DocumentId, DocumentKind, DocumentResource,
    DomainError, EditHistory, FaceKey, FeatureId, ParameterId, ProvenanceRecord, Quantity,
    RecipeIdAllocator, ReferenceKey, ResourceContents, SUMMARY_INFORMATION, SemanticReferenceName,
    Severity, USER_DEFINED, topology_reference_document,
};
use std::collections::BTreeSet;

#[derive(Clone)]
struct DummyDocument {
    base: DocumentBase,
    revision: u32,
}

impl Document for DummyDocument {
    fn kind(&self) -> DocumentKind {
        DocumentKind::Assembly
    }
    fn base(&self) -> &DocumentBase {
        &self.base
    }
    fn base_mut(&mut self) -> &mut DocumentBase {
        &mut self.base
    }
    fn on_parameters_changed(&mut self, changed: &[ParameterId]) -> Result<(), DomainError> {
        self.revision += changed.len() as u32;
        Ok(())
    }
}

#[test]
fn foundation_public_facade_round_trips_ids_quantities_and_history() {
    let doc_id = DocumentId::new(10).unwrap();
    let feat_id = FeatureId::new(20).unwrap();
    let body = BodyKey::decode_hex("01020304").unwrap();
    let face = FaceKey::new(vec![0xaa, 0xbb]).unwrap();
    let reference = ReferenceKey::decode_hex("cafe").unwrap();
    let prov = ProvenanceRecord::new(doc_id, feat_id, "side-face", reference).unwrap();
    assert_eq!(body.encode_hex(), "01020304");
    assert_eq!(face.encode_hex(), "aabb");
    assert_eq!(prov.feature, feat_id);

    let q = Quantity::new(10.0, Dimension::Length);
    assert_eq!(q.checked_add(q).unwrap().value, 20.0);

    let mut alloc = RecipeIdAllocator::default();
    assert_eq!(alloc.allocate().unwrap(), 1);

    let doc = DummyDocument {
        base: DocumentBase::new(doc_id, "Assembly1"),
        revision: 0,
    };
    let mut history = EditHistory::new(doc, 8);
    let tx = history.begin_transaction().unwrap();
    tx.on_parameters_changed(&[ParameterId::new(1).unwrap()])
        .unwrap();
    history.commit().unwrap();
    assert_eq!(history.current().revision, 1);
    assert_eq!(history.current().kind(), DocumentKind::Assembly);

    let diag = Diagnostic::new(Severity::Warning, "W01", "stale")
        .with_defect(Defect::new("W01", "Asm", "0", "1"));
    assert_eq!(diag.code, "W01");
}

#[test]
fn foundation_document_metadata_properties_resources_and_derived_references() {
    let mut base = DocumentBase::new(DocumentId::new(7).unwrap(), "Bracket");
    let meta = base.metadata_mut();
    assert_eq!(
        meta.properties
            .sets()
            .iter()
            .map(|s| s.name.as_str())
            .collect::<Vec<_>>(),
        [
            SUMMARY_INFORMATION,
            DOCUMENT_SUMMARY,
            DESIGN_TRACKING,
            USER_DEFINED
        ]
    );
    assert!(meta.properties.ensure_set("Manufacturing").unwrap());
    assert!(!meta.properties.ensure_set("Manufacturing").unwrap());
    assert!(meta.properties.ensure_set("").is_err());
    meta.properties
        .put(USER_DEFINED, "Width", VariantValue::Double(25.0))
        .unwrap();
    assert!(
        meta.properties
            .set_from_parameter(USER_DEFINED, "Width", "width".into())
    );
    assert!(
        !meta
            .properties
            .set_from_parameter(USER_DEFINED, "Missing", "x".into())
    );
    assert_eq!(
        meta.properties
            .info(USER_DEFINED, "Width")
            .unwrap()
            .from_parameter,
        "width"
    );
    meta.properties
        .put(
            USER_DEFINED,
            "PartLinTol1",
            VariantValue::String("0.1".into()),
        )
        .unwrap();
    let keep: BTreeSet<&str> = ["width"].into_iter().collect();
    meta.properties.retain_parameter_properties(&keep);
    assert!(meta.properties.get(USER_DEFINED, "Width").is_some());
    meta.properties
        .retain_in_set(USER_DEFINED, |p| !p.name.starts_with("PartLinTol"));
    assert!(meta.properties.get(USER_DEFINED, "PartLinTol1").is_none());
    assert!(meta.properties.remove(USER_DEFINED, "Width"));
    assert!(!meta.properties.remove(USER_DEFINED, "Width"));
    assert!(
        meta.properties
            .put("", "Bad", VariantValue::Boolean(true))
            .is_err()
    );
    assert!(
        meta.properties
            .put(USER_DEFINED, "NaN", VariantValue::Double(f64::NAN))
            .is_err()
    );

    let utf8_res = DocumentResource::imported("ObjFile", "mesh.obj", b"v 0 0 0\n");
    assert_eq!(
        utf8_res.contents,
        ResourceContents::Utf8("v 0 0 0\n".into())
    );
    let bin_res = DocumentResource::imported("Bin", "a.bin", &[0, 1, 2]);
    assert_eq!(bin_res.contents, ResourceContents::Binary(vec![0, 1, 2]));
    meta.resources.insert("mesh".into(), utf8_res);

    let doc: DocumentGuid = "11111111-2222-3333-4444-555555555555".parse().unwrap();
    let parent = SemanticReferenceName::new(doc, 1, 1, "sketch-prism", "start", &[7])
        .unwrap()
        .encode()
        .unwrap();
    let derived =
        DerivedReferenceName::new(doc, 2, 1, "fillet-face", std::slice::from_ref(&parent))
            .unwrap()
            .encode()
            .unwrap();
    assert_eq!(topology_reference_document(&derived).unwrap(), doc);
    let decoded = DerivedReferenceName::decode(&derived).unwrap();
    assert_eq!(decoded.document(), doc);
    assert_eq!(decoded.feature(), 2);

    // Exercise unit display formatting options (decimal, fractional, architectural, DMS).
    use oblikovati_api::types::{DISPLAY_FORMAT_ARCHITECTURAL, DISPLAY_FORMAT_FRACTIONAL};
    use oblikovati_foundation::{AngleFormat, DisplayOptions, UnitsOfMeasure};
    let mut units = UnitsOfMeasure::default();
    let len = Quantity::new(2.54, Dimension::Length);
    let ang = Quantity::new(std::f64::consts::FRAC_PI_4, Dimension::Angle);
    assert_eq!(units.format_display(len).unwrap(), "25.400 mm");
    assert_eq!(units.format_precise(len).unwrap(), "25.4 mm");
    assert_eq!(units.format_fixed_value(len, 2).unwrap(), "25.40");
    assert_eq!(units.measured_expression(len).unwrap(), "25.4 mm");
    units
        .set_display_options(DisplayOptions {
            length_precision: 4,
            angle_precision: 2,
            length_format: DISPLAY_FORMAT_FRACTIONAL,
            angle_format: AngleFormat::DegreesMinutesSeconds,
        })
        .unwrap();
    assert!(units.format_display(len).unwrap().contains("mm"));
    assert!(units.format_display(ang).unwrap().contains('°'));
    assert!(
        units
            .display_rounded_expression(ang)
            .unwrap()
            .contains("deg")
    );
    units
        .set_display_options(DisplayOptions {
            length_format: DISPLAY_FORMAT_ARCHITECTURAL,
            ..DisplayOptions::default()
        })
        .unwrap();
    assert!(units.format_display(len).unwrap().contains('"'));
}

#[test]
fn a_converted_value_has_no_noise_of_the_conversion() {
    let mut units = oblikovati_foundation::UnitsOfMeasure::default();
    for (centimeters, shown) in [
        (2.01, "20.1 mm"),
        (0.07, "0.7 mm"),
        (-2.01, "-20.1 mm"),
        (0.0, "0 mm"),
        (1.0 / 3.0, "3.333333333333333 mm"),
        (2.0000000000001, "20.000000000001 mm"),
    ] {
        let length = Quantity::new(centimeters, Dimension::Length);
        assert_eq!(units.format_precise(length).unwrap(), shown);
    }
    // A value in its stored unit keeps each digit.
    units.set_preferred(Dimension::Length, "cm").unwrap();
    let length = Quantity::new(0.1 + 0.2, Dimension::Length);
    assert_eq!(
        units.format_precise(length).unwrap(),
        "0.30000000000000004 cm"
    );
}

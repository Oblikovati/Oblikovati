// SPDX-License-Identifier: GPL-2.0-only

use oblikovati_foundation::{
    BodyKey, Defect, Diagnostic, DiagnosticSeverity, Dimension, Document, DocumentBase, DocumentId,
    DocumentKind, DomainError, EdgeKey, EditHistory, FaceKey, FeatureId, OccurrenceId, ParameterId,
    PropertyValue, ProvenanceKind, ProvenanceRecord, Quantity, RawPackageSections,
    RecipeIdAllocator, ReferenceKey, SketchEntityId, SketchId, UnitRegistry, Vec3, VertexKey,
};
use std::str::FromStr;

#[derive(Clone, Debug, PartialEq)]
struct SamplePart {
    base: DocumentBase,
    width_mm: f64,
    dirty_parameters: Vec<ParameterId>,
}

impl Document for SamplePart {
    fn kind(&self) -> DocumentKind {
        DocumentKind::Part
    }

    fn base(&self) -> &DocumentBase {
        &self.base
    }

    fn base_mut(&mut self) -> &mut DocumentBase {
        &mut self.base
    }

    fn on_parameters_changed(&mut self, changed: &[ParameterId]) -> Result<(), DomainError> {
        self.dirty_parameters.extend_from_slice(changed);
        Ok(())
    }

    fn encode_package(&self) -> Result<RawPackageSections, DomainError> {
        let mut pkg = RawPackageSections::new(3, self.kind(), self.base.display_name());
        pkg.sections
            .insert("part".into(), format!("width_mm: {}\n", self.width_mm));
        Ok(pkg)
    }

    fn decode_package(id: DocumentId, sections: &RawPackageSections) -> Result<Self, DomainError> {
        let line = sections
            .sections
            .get("part")
            .ok_or_else(|| DomainError::codec("part", "missing part section"))?;
        let width_mm = line
            .trim()
            .strip_prefix("width_mm:")
            .and_then(|v| v.trim().parse::<f64>().ok())
            .ok_or_else(|| DomainError::codec("part", format!("invalid width_mm in {line:?}")))?;
        Ok(Self {
            base: DocumentBase::new(id, sections.display_name.clone()),
            width_mm,
            dirty_parameters: Vec::new(),
        })
    }
}

#[test]
fn foundation_public_facade_round_trips_ids_keys_units_and_history() {
    let doc_id = DocumentId::from_str("10").unwrap();
    let _ = (
        FeatureId::try_new(1).unwrap(),
        SketchId::try_new(2).unwrap(),
        SketchEntityId::try_new(3).unwrap(),
        OccurrenceId::try_new(4).unwrap(),
    );
    let param_id = ParameterId::try_new(5).unwrap();

    let mut alloc = RecipeIdAllocator::new();
    alloc.reserve(2).unwrap();
    assert_eq!(alloc.allocate(), 1);
    assert_eq!(alloc.claim_reserved(2).unwrap(), 2);

    let body = BodyKey::parse("solid-1").unwrap();
    let face = FaceKey::parse("cap-top").unwrap();
    let edge = EdgeKey::parse("rim-0").unwrap();
    let vertex = VertexKey::parse("corner-0").unwrap();
    let prov = ProvenanceRecord::new(
        ReferenceKey::Face(face.clone()),
        1,
        ProvenanceKind::Created,
        vec![
            ReferenceKey::Body(body),
            ReferenceKey::Edge(edge),
            ReferenceKey::Vertex(vertex),
        ],
    );
    assert_eq!(prov.parents.len(), 3);

    let units = UnitRegistry::default();
    let q = units.to_working(50.0, "mm").unwrap();
    assert_eq!(q, Quantity::new(5.0, Dimension::Length));
    assert_eq!(units.format(q), "50.000 mm");

    let normal = Vec3::new(1.0, 0.0, 0.0).cross(Vec3::new(0.0, 1.0, 0.0));
    assert_eq!(normal, Vec3::new(0.0, 0.0, 1.0));

    let diag = Diagnostic::new(DiagnosticSeverity::Warning, "W01", "Part1", "check");
    assert!(!diag.is_error());
    let defect = Defect::new("Fillet1", "E01", "failed");
    assert_eq!(defect.entity, "Fillet1");

    let mut base = DocumentBase::new(doc_id, "Bracket");
    base.set_display_name("Bracket_v2");
    base.metadata_mut()
        .properties
        .insert("PartNumber".into(), PropertyValue::Text("BRK-01".into()));
    base.mark_clean();
    assert!(!base.is_dirty());

    let mut history = EditHistory::new(SamplePart {
        base,
        width_mm: 20.0,
        dirty_parameters: vec![],
    });
    history
        .transact("Resize width", |part| {
            part.width_mm = 40.0;
            part.on_parameters_changed(&[param_id])
        })
        .unwrap();
    assert_eq!(history.current().width_mm, 40.0);
    assert_eq!(history.current().dirty_parameters, vec![param_id]);

    let encoded = history.current().encode_package().unwrap();
    let decoded = SamplePart::decode_package(doc_id, &encoded).unwrap();
    assert_eq!(decoded.width_mm, 40.0);
    assert_eq!(decoded.base().display_name(), "Bracket_v2");

    history.undo().unwrap();
    assert_eq!(history.current().width_mm, 20.0);
    history.redo().unwrap();
    assert_eq!(history.current().width_mm, 40.0);
}

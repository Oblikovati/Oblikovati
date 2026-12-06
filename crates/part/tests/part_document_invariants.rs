// SPDX-License-Identifier: GPL-2.0-only
//! Aggregate-root encapsulation and cross-field invariant tests for `PartDocument`.

use crate::support::{part_doc, rect_sketch, xy_at_z};
use oblikovati_foundation::{Document, DocumentKind};
use oblikovati_part::{PartEvaluationService, PartFeatureDefinition};

#[test]
fn part_document_composes_document_base_with_distinct_guid_per_document_id() {
    let a = part_doc(1, "PartA");
    let b = part_doc(2, "PartB");
    assert_eq!(a.kind(), DocumentKind::Part);
    assert_eq!(a.base().metadata().display_name, "PartA");
    assert_ne!(a.guid(), b.guid());
    assert_eq!(a.generation(), 1);
}

#[test]
fn part_document_refuses_deleting_referenced_sketch_parameter_or_upstream_feature() {
    let mut doc = part_doc(10, "Guarded");
    let depth_param = doc.add_user_parameter("depth", "2 cm").unwrap();
    let (sketch, selection) = rect_sketch(0.0, 0.0, 2.0, 2.0);
    let sketch_id = doc.add_sketch("Sketch1", xy_at_z(0.0), sketch).unwrap();

    let ext = doc
        .append_feature(
            "Extrusion1",
            PartFeatureDefinition::extrude_parameter(sketch_id, selection, depth_param.raw())
                .unwrap(),
        )
        .unwrap();
    let wp = doc
        .append_feature(
            "WorkPlane1",
            PartFeatureDefinition::work_plane_fixed(xy_at_z(1.0)),
        )
        .unwrap();
    let wp_off = doc
        .append_feature(
            "WorkPlane2",
            PartFeatureDefinition::work_plane_offset_from_plane(wp, 2.0),
        )
        .unwrap();

    assert!(doc.delete_sketch(sketch_id).is_err());
    assert!(doc.remove_parameter("depth").is_err());
    assert!(doc.delete_feature(wp).is_err());
    assert!(doc.reorder_feature(wp_off, 0).is_err());

    doc.delete_feature(wp_off).unwrap();
    doc.delete_feature(wp).unwrap();
    doc.delete_feature(ext).unwrap();
    doc.delete_sketch(sketch_id).unwrap();
    doc.remove_parameter("depth").unwrap();
}

#[test]
fn eop_rollback_and_suppression_control_active_evaluated_bodies() {
    let mut doc = part_doc(11, "RollbackPart");
    let (s1, sel1) = rect_sketch(0.0, 0.0, 2.0, 2.0);
    let sk1 = doc.add_sketch("Sketch1", xy_at_z(0.0), s1).unwrap();
    let f1 = doc
        .append_feature(
            "Extrusion1",
            PartFeatureDefinition::extrude_new_body(sk1, sel1, 2.0, 0.0).unwrap(),
        )
        .unwrap();

    let (s2, sel2) = rect_sketch(5.0, 0.0, 1.0, 1.0);
    let sk2 = doc.add_sketch("Sketch2", xy_at_z(0.0), s2).unwrap();
    let f2 = doc
        .append_feature(
            "Extrusion2",
            PartFeatureDefinition::extrude_new_body(sk2, sel2, 1.0, 0.0).unwrap(),
        )
        .unwrap();

    let mut svc = PartEvaluationService::new();
    assert_eq!(svc.evaluate(&mut doc).unwrap().body_count(), 2);

    doc.set_end_of_part(Some(1)).unwrap();
    assert_eq!(svc.evaluate(&mut doc).unwrap().body_count(), 1);

    doc.set_end_of_part(None).unwrap();
    doc.set_suppressed(f2, true).unwrap();
    assert_eq!(svc.evaluate(&mut doc).unwrap().body_count(), 1);

    doc.set_suppressed(f1, true).unwrap();
    assert_eq!(svc.evaluate(&mut doc).unwrap().body_count(), 0);
}

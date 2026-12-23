// SPDX-License-Identifier: GPL-2.0-only
//! Aggregate-root encapsulation and cross-field invariant tests for `PartDocument`.

use crate::support::{VOLUME_TOL, parametric_rect_sketch, part_doc, rect_sketch, xy_at_z};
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

#[test]
fn model_states_sync_per_member_suppression_and_parameter_table_switching() {
    let mut doc = part_doc(12, "ModelStatePart");
    let w = doc.add_user_parameter("w", "2 cm").unwrap();
    let h = doc.add_user_parameter("h", "2 cm").unwrap();
    let (s1, sel1) = parametric_rect_sketch(2.0, 2.0, w.raw(), h.raw());
    let sk1 = doc.add_sketch("BaseSketch", xy_at_z(0.0), s1).unwrap();
    let f1 = doc
        .append_feature(
            "BaseBox",
            PartFeatureDefinition::extrude_new_body(sk1, sel1, 1.0, 0.0).unwrap(),
        )
        .unwrap();
    let (s2, sel2) = rect_sketch(5.0, 0.0, 1.0, 1.0);
    let sk2 = doc.add_sketch("BossSketch", xy_at_z(0.0), s2).unwrap();
    let f2 = doc
        .append_feature(
            "SideBox",
            PartFeatureDefinition::extrude_new_body(sk2, sel2, 1.0, 0.0).unwrap(),
        )
        .unwrap();

    let large = doc.add_model_state("Large").unwrap();
    doc.set_active_model_state(large).unwrap();
    doc.set_suppressed(f2, true).unwrap();
    doc.set_parameter_expression("w", "5 cm").unwrap();
    assert!(doc.feature_suppressed(f2).unwrap());

    let mut svc = PartEvaluationService::new();
    let eval_large = svc.evaluate(&mut doc).unwrap();
    assert_eq!(eval_large.body_count(), 1);
    assert!(
        (eval_large.physical_properties(f1).unwrap().geometry.volume - 10.0).abs() < VOLUME_TOL
    );

    // Switch back to Primary -> SideBox unsuppressed, w restored to 2 cm -> volume 4.0 cm^3.
    doc.set_active_model_state(1).unwrap();
    assert!(!doc.feature_suppressed(f2).unwrap());
    let eval_primary = svc.evaluate(&mut doc).unwrap();
    assert_eq!(eval_primary.body_count(), 2);
    assert!(
        (eval_primary
            .physical_properties(f1)
            .unwrap()
            .geometry
            .volume
            - 4.0)
            .abs()
            < VOLUME_TOL
    );
}

#[test]
fn delete_feature_refuses_work_plane_still_hosting_a_sketch() {
    let mut doc = part_doc(13, "HostedSketchGuard");
    let wp = doc
        .append_feature(
            "WorkPlane1",
            PartFeatureDefinition::work_plane_fixed(xy_at_z(2.5)),
        )
        .unwrap();
    let (s, _) = rect_sketch(0.0, 0.0, 1.0, 1.0);
    let sk = doc.add_sketch("Hosted", xy_at_z(0.0), s).unwrap();
    doc.attach_sketch_to_work_plane(sk, wp).unwrap();

    assert!(doc.delete_feature(wp).is_err());
    doc.delete_sketch(sk).unwrap();
    doc.delete_feature(wp).unwrap();
}

#[test]
fn a_new_feature_of_a_rolled_back_part_goes_to_the_marker() {
    let mut doc = part_doc(14, "RolledBack");
    let plane = |height| PartFeatureDefinition::work_plane_fixed(xy_at_z(height));
    let first = doc.append_feature("First", plane(1.0)).unwrap();
    let last = doc.append_feature("Last", plane(2.0)).unwrap();
    doc.set_end_of_part(Some(1)).unwrap();
    let middle = doc.append_feature("Middle", plane(3.0)).unwrap();
    let order = |doc: &oblikovati_part::PartDocument| -> Vec<_> {
        let features = doc.features().features().iter();
        features.map(|feature| feature.id()).collect()
    };
    assert_eq!(order(&doc), [first, middle, last]);
    assert_eq!(doc.features().end_of_part(), Some(2));
    let evaluated = PartEvaluationService::new().evaluate(&mut doc).unwrap();
    assert!(evaluated.datum_plane(middle).is_ok());
    // A feature cannot use a plane that comes after the marker.
    let behind = PartFeatureDefinition::work_plane_offset_from_plane(last, 1.0);
    assert!(doc.append_feature("Behind", behind).is_err());
    assert_eq!(order(&doc), [first, middle, last]);
    assert_eq!(doc.features().end_of_part(), Some(2));
}

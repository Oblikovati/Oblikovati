// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for [`AssemblyConstraintRef::from_entity`].

use super::{AssemblyConstraintRef, map_assembly_entity, map_occurrence_entity, origin_axis_label};

#[test]
fn a_picked_plane_keeps_its_own_name() {
    let picked = AssemblyConstraintRef::from_entity(Some("Bolt:1"), "xz");
    assert_eq!(
        picked,
        AssemblyConstraintRef::OccurrenceOriginPlane {
            occurrence: "Bolt:1".into(),
            plane: "XZ Plane".into(),
        }
    );
}

#[test]
fn assembly_entities_resolve_without_an_occurrence() {
    assert_eq!(
        AssemblyConstraintRef::from_entity(None, "origin"),
        AssemblyConstraintRef::AssemblyOriginCenterPoint
    );
    assert_eq!(
        AssemblyConstraintRef::from_entity(None, "Y Axis"),
        AssemblyConstraintRef::AssemblyOriginAxis("Y Axis".into())
    );
}

#[test]
fn a_picked_face_keeps_its_face_id() {
    let picked = AssemblyConstraintRef::from_entity(Some("Bolt:1"), "face:+x");
    assert!(matches!(
        picked,
        AssemblyConstraintRef::OccurrencePlanarFace { face_id, normal, .. }
            if face_id == "face:+x" && normal == [1.0, 0.0, 0.0]
    ));
}

#[test]
fn origin_axis_labels_cover_short_and_long_names_only() {
    assert_eq!(origin_axis_label("x"), Some("X Axis".into()));
    assert_eq!(origin_axis_label("y axis"), Some("Y Axis".into()));
    assert_eq!(origin_axis_label("z"), Some("Z Axis".into()));
    assert_eq!(origin_axis_label("xy plane"), None);
}

#[test]
fn assembly_and_occurrence_entities_share_the_axis_mapping() {
    assert_eq!(
        map_assembly_entity(" Y Axis "),
        AssemblyConstraintRef::AssemblyOriginAxis("Y Axis".into())
    );
    assert_eq!(
        map_assembly_entity("origin"),
        AssemblyConstraintRef::AssemblyOriginCenterPoint
    );
    assert_eq!(
        map_occurrence_entity("Bolt:1".into(), "z"),
        AssemblyConstraintRef::OccurrenceOriginAxis {
            occurrence: "Bolt:1".into(),
            axis: "Z Axis".into(),
        }
    );
}

// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for wire constraint entity mapping (#4302).

use super::{map_assembly_entity, map_occurrence_entity, origin_axis_label};
use crate::assembly_constraint::AssemblyConstraintRef;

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

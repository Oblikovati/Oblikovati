// SPDX-License-Identifier: GPL-2.0-only
use super::*;

#[test]
fn spatial_labels_and_helix_start_point_match_expected_geometry() {
    assert_eq!(GuiSpatialAxis::Xy.label(), "XY");
    assert_eq!(GuiSpatialProjectDirection::OriginZ.label(), "Z Axis");
    assert_eq!(GuiSpatialPointImportMode::ALL.len(), 3);
    assert_eq!(
        GuiSpatialEquationCoordinateSystem::Cylindrical.label(),
        "Cylindrical"
    );
    let start = default_helix_start_point([0.0, 0.0, 0.0], [0.0, 0.0, 10.0], 2.0).unwrap();
    assert!((start[0].hypot(start[1]) - 1.0).abs() < 1e-12);
    assert_eq!(default_helix_start_point([0.0; 3], [0.0; 3], 2.0), None);
}

#[test]
fn assembly_relationship_and_expression_syntax_checks_work() {
    assert!(GuiAssemblyRelationshipKind::Rigid.is_joint());
    assert!(!GuiAssemblyRelationshipKind::Mate.is_joint());
    assert_eq!(GuiAssemblyRelationshipKind::Flush.display_name(), "Flush");
    assert_eq!(
        GuiCopyComponentStatus::default(),
        GuiCopyComponentStatus::Copy
    );
    for valid in [
        "10",
        "2*6",
        "width * 2",
        "2 mm * 6",
        "sin(45 deg)",
        "(1+2) mm",
    ] {
        assert!(expression_syntax_valid(valid), "{valid:?}");
    }
    for invalid in ["", "2*", "(", "1e+", "sin()"] {
        assert!(!expression_syntax_valid(invalid), "{invalid:?}");
    }
}

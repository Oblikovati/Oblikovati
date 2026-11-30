// SPDX-License-Identifier: GPL-2.0-only
use super::*;

#[test]
fn multi_body_study_is_not_ready() {
    let study = ShapeGeneratorStudy::default();
    let readiness = evaluate_readiness(&study, 2);
    assert!(!readiness.run_enabled);
    assert!(
        readiness
            .warnings
            .iter()
            .any(|w| w.contains("single body is required"))
    );
}

#[test]
fn single_body_without_loads_or_constraints_reports_both() {
    let study = ShapeGeneratorStudy::default();
    let readiness = evaluate_readiness(&study, 1);
    assert!(!readiness.run_enabled);
    assert!(readiness.warnings.iter().any(|w| w.contains("No load")));
    assert!(
        readiness
            .warnings
            .iter()
            .any(|w| w.contains("No constraint"))
    );
}

#[test]
fn load_on_fixed_face_warns_and_produces_no_results() {
    let mut study = ShapeGeneratorStudy::default();
    study.constraints.push(StudyConstraint {
        id: 1,
        name: "Fixed Constraint:1".into(),
        kind: StudyConstraintKind::Fixed {
            face_ref: "face-top".into(),
            face_center: [0.0, 0.0, 2.0],
            face_normal: [0.0, 0.0, 1.0],
        },
    });
    study.loads.push(StudyLoad {
        id: 2,
        name: "Force:1".into(),
        kind: StudyLoadKind::Force {
            face_ref: "face-top".into(),
            face_center: [0.0, 0.0, 2.0],
            face_normal: [0.0, 0.0, 1.0],
            magnitude_n: 100.0,
            use_vector_components: false,
            components_n: [0.0, 0.0, -100.0],
            display_glyph: true,
            glyph_scale: 1.0,
        },
    });
    let readiness = evaluate_readiness(&study, 1);
    assert!(readiness.run_enabled);
    assert!(
        readiness
            .warnings
            .iter()
            .any(|w| w.contains("fixed constraints"))
    );
    let outcome = run_study(&study, 1, 0.156, 24, 44);
    match outcome {
        StudyRunOutcome::NoResults { summary, warning } => {
            assert!(summary.contains("not obtained"));
            assert!(warning.contains("Non-zero strain energy"));
        }
        other => panic!("expected NoResults, got {other:?}"),
    }
}

#[test]
fn load_on_opposite_face_produces_reduced_mass_result() {
    let mut study = ShapeGeneratorStudy::default();
    study.constraints.push(StudyConstraint {
        id: 1,
        name: "Fixed Constraint:1".into(),
        kind: StudyConstraintKind::Fixed {
            face_ref: "face-top".into(),
            face_center: [0.0, 0.0, 2.0],
            face_normal: [0.0, 0.0, 1.0],
        },
    });
    study.loads.push(StudyLoad {
        id: 2,
        name: "Force:1".into(),
        kind: StudyLoadKind::Force {
            face_ref: "face-top".into(),
            face_center: [0.0, 0.0, 2.0],
            face_normal: [0.0, 0.0, 1.0],
            magnitude_n: 100.0,
            use_vector_components: false,
            components_n: [0.0, 0.0, -100.0],
            display_glyph: true,
            glyph_scale: 1.0,
        },
    });
    study.loads.push(StudyLoad {
        id: 3,
        name: "Force:2".into(),
        kind: StudyLoadKind::Force {
            face_ref: "face-bottom".into(),
            face_center: [0.0, 0.0, 0.0],
            face_normal: [0.0, 0.0, -1.0],
            magnitude_n: 1.0,
            use_vector_components: false,
            components_n: [0.0, 0.0, 1.0],
            display_glyph: true,
            glyph_scale: 1.0,
        },
    });
    let outcome = run_study(&study, 1, 0.200, 128, 252);
    match outcome {
        StudyRunOutcome::Solved(result) => {
            assert!((result.original_mass_kg - 0.200).abs() < 1e-9);
            assert!(result.new_mass_kg < result.original_mass_kg);
            assert!((result.mass_reduction_percent - 60.0).abs() < 1e-6);
        }
        other => panic!("expected Solved, got {other:?}"),
    }
}

#[test]
fn minimum_member_size_zero_is_invalid_when_enabled() {
    let mut settings = ShapeGeneratorSettings::default();
    assert!(!settings.minimum_member_size_invalid());
    settings.minimum_member_size_enabled = true;
    assert!(settings.minimum_member_size_invalid());
    settings.minimum_member_size_mm = 2.5;
    assert!(!settings.minimum_member_size_invalid());
}

#[test]
fn html_report_and_ascii_stl_export_well_formed_content() {
    let study = ShapeGeneratorStudy {
        result: Some(ShapeGeneratorResult {
            original_mass_kg: 0.200,
            new_mass_kg: 0.080,
            mass_reduction_percent: 60.0,
            mesh_vertex_count: 8,
            mesh_triangle_count: 12,
            promoted_to_part: false,
            promoted_name: None,
        }),
        ..Default::default()
    };
    let html = render_html_report(&study, &ReportOptions::default(), "Bracket");
    assert!(html.contains("<!DOCTYPE html>"));
    assert!(html.contains("0.2000 kg"));
    assert!(html.contains("60.0%"));
    assert!(!ReportFormat::Pdf.supports_dynamic_content());
    assert!(ReportFormat::WebPageSingleFile.supports_dynamic_content());

    let stl = write_ascii_stl(
        "Shape Result",
        &[([0.0, 0.0, 0.0], [10.0, 0.0, 0.0], [0.0, 10.0, 0.0])],
    );
    assert!(stl.starts_with("solid Shape_Result\n"));
    assert!(stl.contains("facet normal"));
    assert!(stl.ends_with("endsolid Shape_Result\n"));
}

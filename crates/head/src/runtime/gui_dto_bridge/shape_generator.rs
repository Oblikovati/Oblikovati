// SPDX-License-Identifier: GPL-2.0-only
//! Boundary conversions for Shape Generator GUI view-model DTOs (#4308).

use oblikovati_gui::declarative::view_models::shape_generator::{
    GuiMassTargetMode, GuiPreserveRegionEntry, GuiPreserveRegionShape, GuiPromoteDestination,
    GuiReportFormat, GuiReportOptions, GuiReportScope, GuiShapeGeneratorMeshSettings,
    GuiShapeGeneratorResult, GuiShapeGeneratorSettings, GuiShapeGeneratorStudy, GuiStudyConstraint,
    GuiStudyConstraintKind, GuiStudyLoad, GuiStudyLoadKind, GuiStudyReadiness, GuiStudyRunOutcome,
    GuiSymmetryPlaneEntry,
};
use oblikovati_model::shape_generator::{
    MassTargetMode, PreserveRegionEntry, PreserveRegionShape, PromoteDestination, ReportFormat,
    ReportOptions, ReportScope, ShapeGeneratorMeshSettings, ShapeGeneratorResult,
    ShapeGeneratorSettings, ShapeGeneratorStudy, StudyConstraint, StudyConstraintKind, StudyLoad,
    StudyLoadKind, StudyReadiness, StudyRunOutcome, SymmetryPlaneEntry,
};

pub(crate) fn sg_settings_to_gui(s: &ShapeGeneratorSettings) -> GuiShapeGeneratorSettings {
    GuiShapeGeneratorSettings {
        target_mode: match s.target_mode {
            MassTargetMode::ReduceByPercent => GuiMassTargetMode::ReduceByPercent,
            MassTargetMode::TargetMass => GuiMassTargetMode::TargetMass,
        },
        target_reduction_percent: s.target_reduction_percent,
        target_mass_kg: s.target_mass_kg,
        minimum_member_size_enabled: s.minimum_member_size_enabled,
        minimum_member_size_mm: s.minimum_member_size_mm,
        mesh_resolution_percent: s.mesh_resolution_percent,
    }
}

pub(crate) fn sg_settings_from_gui(s: GuiShapeGeneratorSettings) -> ShapeGeneratorSettings {
    ShapeGeneratorSettings {
        target_mode: match s.target_mode {
            GuiMassTargetMode::ReduceByPercent => MassTargetMode::ReduceByPercent,
            GuiMassTargetMode::TargetMass => MassTargetMode::TargetMass,
        },
        target_reduction_percent: s.target_reduction_percent,
        target_mass_kg: s.target_mass_kg,
        minimum_member_size_enabled: s.minimum_member_size_enabled,
        minimum_member_size_mm: s.minimum_member_size_mm,
        mesh_resolution_percent: s.mesh_resolution_percent,
    }
}

pub(crate) fn sg_mesh_settings_to_gui(
    m: &ShapeGeneratorMeshSettings,
) -> GuiShapeGeneratorMeshSettings {
    GuiShapeGeneratorMeshSettings {
        average_element_size: m.average_element_size,
        minimum_element_size: m.minimum_element_size,
        grading_factor: m.grading_factor,
        maximum_turn_angle_deg: m.maximum_turn_angle_deg,
    }
}

pub(crate) fn sg_mesh_settings_from_gui(
    m: GuiShapeGeneratorMeshSettings,
) -> ShapeGeneratorMeshSettings {
    ShapeGeneratorMeshSettings {
        average_element_size: m.average_element_size,
        minimum_element_size: m.minimum_element_size,
        grading_factor: m.grading_factor,
        maximum_turn_angle_deg: m.maximum_turn_angle_deg,
    }
}

pub(crate) fn sg_preserve_shape_to_gui(s: PreserveRegionShape) -> GuiPreserveRegionShape {
    match s {
        PreserveRegionShape::Box => GuiPreserveRegionShape::Box,
        PreserveRegionShape::Cylinder => GuiPreserveRegionShape::Cylinder,
    }
}

pub(crate) fn sg_preserve_shape_from_gui(s: GuiPreserveRegionShape) -> PreserveRegionShape {
    match s {
        GuiPreserveRegionShape::Box => PreserveRegionShape::Box,
        GuiPreserveRegionShape::Cylinder => PreserveRegionShape::Cylinder,
    }
}

pub(crate) fn sg_constraint_kind_to_gui(k: &StudyConstraintKind) -> GuiStudyConstraintKind {
    match k {
        StudyConstraintKind::Fixed {
            face_ref,
            face_center,
            face_normal,
        } => GuiStudyConstraintKind::Fixed {
            face_ref: face_ref.clone(),
            face_center: *face_center,
            face_normal: *face_normal,
        },
        StudyConstraintKind::Frictionless {
            face_ref,
            face_center,
            face_normal,
        } => GuiStudyConstraintKind::Frictionless {
            face_ref: face_ref.clone(),
            face_center: *face_center,
            face_normal: *face_normal,
        },
        StudyConstraintKind::Pin {
            face_ref,
            face_center,
            axis,
            fix_radial,
            fix_axial,
            fix_tangential,
        } => GuiStudyConstraintKind::Pin {
            face_ref: face_ref.clone(),
            face_center: *face_center,
            axis: *axis,
            fix_radial: *fix_radial,
            fix_axial: *fix_axial,
            fix_tangential: *fix_tangential,
        },
    }
}

pub(crate) fn sg_constraint_kind_from_gui(k: GuiStudyConstraintKind) -> StudyConstraintKind {
    match k {
        GuiStudyConstraintKind::Fixed {
            face_ref,
            face_center,
            face_normal,
        } => StudyConstraintKind::Fixed {
            face_ref,
            face_center,
            face_normal,
        },
        GuiStudyConstraintKind::Frictionless {
            face_ref,
            face_center,
            face_normal,
        } => StudyConstraintKind::Frictionless {
            face_ref,
            face_center,
            face_normal,
        },
        GuiStudyConstraintKind::Pin {
            face_ref,
            face_center,
            axis,
            fix_radial,
            fix_axial,
            fix_tangential,
        } => StudyConstraintKind::Pin {
            face_ref,
            face_center,
            axis,
            fix_radial,
            fix_axial,
            fix_tangential,
        },
    }
}

pub(crate) fn sg_load_kind_to_gui(k: &StudyLoadKind) -> GuiStudyLoadKind {
    match k {
        StudyLoadKind::Force {
            face_ref,
            face_center,
            face_normal,
            magnitude_n,
            use_vector_components,
            components_n,
            display_glyph,
            glyph_scale,
        } => GuiStudyLoadKind::Force {
            face_ref: face_ref.clone(),
            face_center: *face_center,
            face_normal: *face_normal,
            magnitude_n: *magnitude_n,
            use_vector_components: *use_vector_components,
            components_n: *components_n,
            display_glyph: *display_glyph,
            glyph_scale: *glyph_scale,
        },
        StudyLoadKind::Pressure {
            face_ref,
            face_center,
            face_normal,
            magnitude_mpa,
            display_glyph,
            glyph_scale,
        } => GuiStudyLoadKind::Pressure {
            face_ref: face_ref.clone(),
            face_center: *face_center,
            face_normal: *face_normal,
            magnitude_mpa: *magnitude_mpa,
            display_glyph: *display_glyph,
            glyph_scale: *glyph_scale,
        },
        StudyLoadKind::Gravity {
            direction_edge_ref,
            direction,
            reversed,
            magnitude_mm_s2,
            use_vector_components,
            components_mm_s2,
            display_glyph,
        } => GuiStudyLoadKind::Gravity {
            direction_edge_ref: direction_edge_ref.clone(),
            direction: *direction,
            reversed: *reversed,
            magnitude_mm_s2: *magnitude_mm_s2,
            use_vector_components: *use_vector_components,
            components_mm_s2: *components_mm_s2,
            display_glyph: *display_glyph,
        },
        StudyLoadKind::Moment {
            face_ref,
            face_center,
            direction_edge_ref,
            axis,
            magnitude_n_mm,
            display_glyph,
            glyph_scale,
        } => GuiStudyLoadKind::Moment {
            face_ref: face_ref.clone(),
            face_center: *face_center,
            direction_edge_ref: direction_edge_ref.clone(),
            axis: *axis,
            magnitude_n_mm: *magnitude_n_mm,
            display_glyph: *display_glyph,
            glyph_scale: *glyph_scale,
        },
        StudyLoadKind::Bearing {
            face_ref,
            face_center,
            axis,
            magnitude_n,
            display_glyph,
            glyph_scale,
        } => GuiStudyLoadKind::Bearing {
            face_ref: face_ref.clone(),
            face_center: *face_center,
            axis: *axis,
            magnitude_n: *magnitude_n,
            display_glyph: *display_glyph,
            glyph_scale: *glyph_scale,
        },
    }
}

pub(crate) fn sg_load_kind_from_gui(k: GuiStudyLoadKind) -> StudyLoadKind {
    match k {
        GuiStudyLoadKind::Force {
            face_ref,
            face_center,
            face_normal,
            magnitude_n,
            use_vector_components,
            components_n,
            display_glyph,
            glyph_scale,
        } => StudyLoadKind::Force {
            face_ref,
            face_center,
            face_normal,
            magnitude_n,
            use_vector_components,
            components_n,
            display_glyph,
            glyph_scale,
        },
        GuiStudyLoadKind::Pressure {
            face_ref,
            face_center,
            face_normal,
            magnitude_mpa,
            display_glyph,
            glyph_scale,
        } => StudyLoadKind::Pressure {
            face_ref,
            face_center,
            face_normal,
            magnitude_mpa,
            display_glyph,
            glyph_scale,
        },
        GuiStudyLoadKind::Gravity {
            direction_edge_ref,
            direction,
            reversed,
            magnitude_mm_s2,
            use_vector_components,
            components_mm_s2,
            display_glyph,
        } => StudyLoadKind::Gravity {
            direction_edge_ref,
            direction,
            reversed,
            magnitude_mm_s2,
            use_vector_components,
            components_mm_s2,
            display_glyph,
        },
        GuiStudyLoadKind::Moment {
            face_ref,
            face_center,
            direction_edge_ref,
            axis,
            magnitude_n_mm,
            display_glyph,
            glyph_scale,
        } => StudyLoadKind::Moment {
            face_ref,
            face_center,
            direction_edge_ref,
            axis,
            magnitude_n_mm,
            display_glyph,
            glyph_scale,
        },
        GuiStudyLoadKind::Bearing {
            face_ref,
            face_center,
            axis,
            magnitude_n,
            display_glyph,
            glyph_scale,
        } => StudyLoadKind::Bearing {
            face_ref,
            face_center,
            axis,
            magnitude_n,
            display_glyph,
            glyph_scale,
        },
    }
}

fn sg_result_to_gui(r: &ShapeGeneratorResult) -> GuiShapeGeneratorResult {
    GuiShapeGeneratorResult {
        original_mass_kg: r.original_mass_kg,
        new_mass_kg: r.new_mass_kg,
        mass_reduction_percent: r.mass_reduction_percent,
        mesh_vertex_count: r.mesh_vertex_count,
        mesh_triangle_count: r.mesh_triangle_count,
        promoted_to_part: r.promoted_to_part,
        promoted_name: r.promoted_name.clone(),
    }
}

pub(crate) fn sg_readiness_to_gui(r: StudyReadiness) -> GuiStudyReadiness {
    GuiStudyReadiness {
        run_enabled: r.run_enabled,
        status: r.status,
        warnings: r.warnings,
    }
}

pub(crate) fn sg_run_outcome_to_gui(o: &StudyRunOutcome) -> GuiStudyRunOutcome {
    match o {
        StudyRunOutcome::Solved(res) => GuiStudyRunOutcome::Solved(sg_result_to_gui(res)),
        StudyRunOutcome::NoResults { summary, warning } => GuiStudyRunOutcome::NoResults {
            summary: summary.clone(),
            warning: warning.clone(),
        },
    }
}

pub(crate) fn sg_report_options_from_gui(o: GuiReportOptions) -> ReportOptions {
    ReportOptions {
        scope: match o.scope {
            GuiReportScope::Complete => ReportScope::Complete,
            GuiReportScope::Custom => ReportScope::Custom,
        },
        format: match o.format {
            GuiReportFormat::WebPageSingleFile => ReportFormat::WebPageSingleFile,
            GuiReportFormat::Html => ReportFormat::Html,
            GuiReportFormat::Rtf => ReportFormat::Rtf,
            GuiReportFormat::Pdf => ReportFormat::Pdf,
            GuiReportFormat::WordDocument => ReportFormat::WordDocument,
        },
        dynamic_content: o.dynamic_content,
        include_author: o.include_author,
        include_summary: o.include_summary,
        include_material: o.include_material,
        include_mesh: o.include_mesh,
        include_loads_constraints: o.include_loads_constraints,
        include_results: o.include_results,
        output_dir: o.output_dir,
        title: o.title,
    }
}

pub(crate) fn sg_promote_dest_from_gui(d: GuiPromoteDestination) -> PromoteDestination {
    match d {
        GuiPromoteDestination::CurrentPartFile => PromoteDestination::CurrentPartFile,
        GuiPromoteDestination::StlFile => PromoteDestination::StlFile,
    }
}

pub(crate) fn sg_study_to_gui(s: &ShapeGeneratorStudy) -> GuiShapeGeneratorStudy {
    GuiShapeGeneratorStudy {
        name: s.name.clone(),
        settings: sg_settings_to_gui(&s.settings),
        mesh_settings: sg_mesh_settings_to_gui(&s.mesh_settings),
        preserve_regions: s
            .preserve_regions
            .iter()
            .map(|r: &PreserveRegionEntry| GuiPreserveRegionEntry {
                id: r.id,
                name: r.name.clone(),
                shape: sg_preserve_shape_to_gui(r.shape),
                face_ref: r.face_ref.clone(),
                center: r.center,
                normal: r.normal,
                radius_mm: r.radius_mm,
                length_mm: r.length_mm,
                width_mm: r.width_mm,
                height_mm: r.height_mm,
                display_glyph: r.display_glyph,
            })
            .collect(),
        symmetry_planes: s
            .symmetry_planes
            .iter()
            .map(|p: &SymmetryPlaneEntry| GuiSymmetryPlaneEntry {
                id: p.id,
                name: p.name.clone(),
                origin: p.origin,
                active_planes: p.active_planes,
                display_glyph: p.display_glyph,
            })
            .collect(),
        constraints: s
            .constraints
            .iter()
            .map(|c: &StudyConstraint| GuiStudyConstraint {
                id: c.id,
                name: c.name.clone(),
                kind: sg_constraint_kind_to_gui(&c.kind),
            })
            .collect(),
        loads: s
            .loads
            .iter()
            .map(|l: &StudyLoad| GuiStudyLoad {
                id: l.id,
                name: l.name.clone(),
                kind: sg_load_kind_to_gui(&l.kind),
            })
            .collect(),
        result: s.result.as_ref().map(sg_result_to_gui),
        next_id: s.next_id,
    }
}

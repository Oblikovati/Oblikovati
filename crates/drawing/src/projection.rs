// SPDX-License-Identifier: GPL-2.0-only
//! Exact HLR drawing view projection over immutable `EvaluatedPart` and `EvaluatedAssembly` snapshots.

use crate::{codec::SavedDrawingLine, model::DrawingBaseViewDefinition, tolerances::NORM_EPS};
use oblikovati_api::types::{
    BASE_VIEW_BACK, BASE_VIEW_BOTTOM, BASE_VIEW_FRONT, BASE_VIEW_ISO, BASE_VIEW_LEFT,
    BASE_VIEW_RIGHT, BASE_VIEW_TOP, BaseViewOrientation, DrawingViewStyle, FROM_BASE_VIEW_STYLE,
    HIDDEN_LINE_REMOVED_VIEW_STYLE, HIDDEN_LINE_VIEW_STYLE, SHADED_HIDDEN_LINE_VIEW_STYLE,
    SHADED_VIEW_STYLE, WIREFRAME_VIEW_STYLE,
};
use oblikovati_assembly::{EvaluatedAssembly, EvaluatedOccurrence};
use oblikovati_foundation::DomainError;
use oblikovati_part::{DrawingProjectionFrame, EvaluatedPart, FeatureEvaluationStatus};

/// Output of projecting an [`EvaluatedPart`] or [`EvaluatedAssembly`] into sheet millimetres.
#[derive(Clone, Debug, PartialEq)]
pub struct ProjectedDrawingView {
    pub visible_count: usize,
    pub hidden_count: usize,
    pub lines: Vec<SavedDrawingLine>,
}

/// Shared Bounded-Context Drawing HLR projection service over immutable evaluated snapshots.
#[derive(Clone, Copy, Debug, Default)]
pub struct DrawingProjectionService;

impl DrawingProjectionService {
    /// Project an immutable [`EvaluatedPart`] snapshot into exact visible/hidden sheet polylines.
    pub fn project_part(
        view: &DrawingBaseViewDefinition,
        part: &EvaluatedPart,
    ) -> Result<ProjectedDrawingView, DomainError> {
        require_part_healthy(part)?;
        validate_view_placement(view)?;
        let origin = part.bounds_center()?;
        let frame = view_frame(view, origin)?;
        let deflection = crate::DISPLAY_MESH.chord_error / view.scale / 10.0;
        let [vis, hid] = part.sample_hlr_polylines(frame, deflection)?;
        build_projected_view(view, &vis, &hid)
    }

    /// Project every visible occurrence of an [`EvaluatedAssembly`] in world coordinates.
    pub fn project_assembly(
        view: &DrawingBaseViewDefinition,
        assembly: &EvaluatedAssembly,
    ) -> Result<ProjectedDrawingView, DomainError> {
        validate_view_placement(view)?;
        let origin = assembly_bounds_center(assembly)?;
        let world_frame = view_frame(view, origin)?;
        let deflection = crate::DISPLAY_MESH.chord_error / view.scale / 10.0;
        let mut all_vis = Vec::new();
        let mut all_hid = Vec::new();
        for occ in assembly.occurrences() {
            append_occurrence_hlr(occ, world_frame, deflection, &mut all_vis, &mut all_hid)?;
        }
        build_projected_view(view, &all_vis, &all_hid)
    }

    /// Slice and project an immutable [`EvaluatedPart`] for a drawing section view.
    pub fn project_section_part(
        view: &DrawingBaseViewDefinition,
        parent_scale: f64,
        spec: &crate::model::DrawingSectionSpec,
        style: DrawingViewStyle,
        part: &EvaluatedPart,
    ) -> Result<crate::SectionProjectionOutput, DomainError> {
        crate::section::project_section_view(view, parent_scale, spec, style, part)
    }

    /// Slice and project an immutable [`EvaluatedAssembly`] for a drawing section view.
    pub fn project_section_assembly(
        view: &DrawingBaseViewDefinition,
        parent_scale: f64,
        spec: &crate::model::DrawingSectionSpec,
        style: DrawingViewStyle,
        assembly: &EvaluatedAssembly,
    ) -> Result<crate::SectionProjectionOutput, DomainError> {
        crate::section::project_section_assembly(view, parent_scale, spec, style, assembly)
    }

    /// Slice and project pre-tessellated triangles for a drawing section view.
    pub fn project_section_from_meshes(
        view: &DrawingBaseViewDefinition,
        parent_scale: f64,
        spec: &crate::model::DrawingSectionSpec,
        style: DrawingViewStyle,
        raw_triangles: &[[[f64; 3]; 3]],
    ) -> Result<crate::SectionProjectionOutput, String> {
        crate::section::project_section_from_meshes(view, parent_scale, spec, style, raw_triangles)
    }

    /// Sample shaded drawing triangles for an immutable [`EvaluatedPart`].
    pub fn sample_shaded_part(
        view: &DrawingBaseViewDefinition,
        part: &EvaluatedPart,
    ) -> Result<Vec<crate::ShadedDrawingTriangle>, DomainError> {
        crate::shaded::sample_shaded_triangles(view, part)
    }

    /// Sample shaded drawing triangles for an immutable [`EvaluatedAssembly`].
    pub fn sample_shaded_assembly(
        view: &DrawingBaseViewDefinition,
        assembly: &EvaluatedAssembly,
    ) -> Result<Vec<crate::ShadedDrawingTriangle>, DomainError> {
        crate::shaded::sample_shaded_triangles_assembly(view, assembly)
    }

    /// Sample shaded drawing triangles from pre-tessellated triangles.
    pub fn sample_shaded_from_meshes(
        view: &DrawingBaseViewDefinition,
        raw_triangles: &[[[f64; 3]; 3]],
    ) -> Result<Vec<crate::ShadedDrawingTriangle>, String> {
        crate::shaded::sample_shaded_triangles_from_meshes(view, raw_triangles)
    }
}

fn append_occurrence_hlr(
    occ: &EvaluatedOccurrence,
    world_frame: DrawingProjectionFrame,
    deflection: f64,
    out_vis: &mut Vec<Vec<[f64; 2]>>,
    out_hid: &mut Vec<Vec<[f64; 2]>>,
) -> Result<(), DomainError> {
    require_part_healthy(&occ.part)?;
    let local_frame = world_to_local_frame(world_frame, &occ.world_transform);
    let [vis, hid] = occ.part.sample_hlr_polylines(local_frame, deflection)?;
    out_vis.extend(vis);
    out_hid.extend(hid);
    Ok(())
}

fn require_part_healthy(part: &EvaluatedPart) -> Result<(), DomainError> {
    for rec in part.health() {
        let unhealthy = matches!(
            rec.status,
            FeatureEvaluationStatus::Failed(_)
                | FeatureEvaluationStatus::Blocked { .. }
                | FeatureEvaluationStatus::ConditionFailed(_)
        );
        if unhealthy {
            return Err(proj_err(
                "sourcePart",
                format!("healthy feature {:?}, got {:?}", rec.feature, rec.status),
            ));
        }
    }
    Ok(())
}

fn validate_view_placement(view: &DrawingBaseViewDefinition) -> Result<(), DomainError> {
    let ok = view.scale.is_finite()
        && view.scale > 0.0
        && view.center_x_mm.is_finite()
        && view.center_y_mm.is_finite()
        && view.rotation_deg.is_finite();
    ok.then_some(()).ok_or_else(|| {
        proj_err(
            "view",
            "positive finite scale, finite center, and finite rotation",
        )
    })
}

fn build_projected_view(
    view: &DrawingBaseViewDefinition,
    vis: &[Vec<[f64; 2]>],
    hid: &[Vec<[f64; 2]>],
) -> Result<ProjectedDrawingView, DomainError> {
    let include_hidden = style_includes_hidden(view.style)?;
    let (sin, cos) = sheet_rotation(view.rotation_deg);
    let mut lines = Vec::with_capacity(vis.len() + usize::from(include_hidden) * hid.len());
    push_mapped_lines(vis, false, view, (sin, cos), &mut lines)?;
    if include_hidden {
        let hidden_flag = view.style != WIREFRAME_VIEW_STYLE;
        push_mapped_lines(hid, hidden_flag, view, (sin, cos), &mut lines)?;
    }
    Ok(ProjectedDrawingView {
        visible_count: vis.len(),
        hidden_count: hid.len(),
        lines,
    })
}

fn push_mapped_lines(
    raw: &[Vec<[f64; 2]>],
    hidden: bool,
    view: &DrawingBaseViewDefinition,
    rot: (f64, f64),
    out: &mut Vec<SavedDrawingLine>,
) -> Result<(), DomainError> {
    for poly in raw {
        if poly.len() < 2 {
            continue;
        }
        let points = poly
            .iter()
            .map(|p| map_sheet_point(*p, view, rot))
            .collect::<Result<Vec<_>, _>>()?;
        out.push(SavedDrawingLine { points, hidden });
    }
    Ok(())
}

fn map_sheet_point(
    pt: [f64; 2],
    view: &DrawingBaseViewDefinition,
    (sin, cos): (f64, f64),
) -> Result<[f64; 2], DomainError> {
    let x = pt[0] * view.scale * 10.0;
    let y = -pt[1] * view.scale * 10.0;
    let mapped = [
        view.center_x_mm + (x * cos - y * sin),
        view.center_y_mm + (x * sin + y * cos),
    ];
    mapped
        .iter()
        .all(|v| v.is_finite())
        .then_some(mapped)
        .ok_or_else(|| proj_err("sheetPoint", "finite sheet millimetre coordinates"))
}

fn style_includes_hidden(style: DrawingViewStyle) -> Result<bool, DomainError> {
    match style {
        HIDDEN_LINE_REMOVED_VIEW_STYLE | SHADED_VIEW_STYLE => Ok(false),
        HIDDEN_LINE_VIEW_STYLE
        | WIREFRAME_VIEW_STYLE
        | SHADED_HIDDEN_LINE_VIEW_STYLE
        | FROM_BASE_VIEW_STYLE => Ok(true),
        _ => Err(proj_err(
            "style",
            format!("canonical drawing view style, got {style:?}"),
        )),
    }
}

fn view_frame(
    view: &DrawingBaseViewDefinition,
    origin: [f64; 3],
) -> Result<DrawingProjectionFrame, DomainError> {
    if let Some(aux) = view.auxiliary_frame {
        return Ok(DrawingProjectionFrame {
            origin,
            normal: aux.normal,
            x_direction: aux.x_direction,
        });
    }
    let (normal, x_direction) = standard_axes(view.orientation)?;
    Ok(DrawingProjectionFrame {
        origin,
        normal,
        x_direction,
    })
}

fn standard_axes(orientation: BaseViewOrientation) -> Result<([f64; 3], [f64; 3]), DomainError> {
    match orientation {
        BASE_VIEW_FRONT => Ok(([0.0, -1.0, 0.0], [-1.0, 0.0, 0.0])),
        BASE_VIEW_BACK => Ok(([0.0, 1.0, 0.0], [1.0, 0.0, 0.0])),
        BASE_VIEW_TOP => Ok(([0.0, 0.0, 1.0], [-1.0, 0.0, 0.0])),
        BASE_VIEW_BOTTOM => Ok(([0.0, 0.0, -1.0], [-1.0, 0.0, 0.0])),
        BASE_VIEW_RIGHT => Ok(([1.0, 0.0, 0.0], [0.0, -1.0, 0.0])),
        BASE_VIEW_LEFT => Ok(([-1.0, 0.0, 0.0], [0.0, 1.0, 0.0])),
        BASE_VIEW_ISO => Ok(([1.0, -1.0, 1.0], [-1.0, -1.0, 0.0])),
        _ => Err(proj_err(
            "orientation",
            format!("standard orientation, got {orientation:?}"),
        )),
    }
}

fn sheet_rotation(deg: f64) -> (f64, f64) {
    match deg.rem_euclid(360.0) {
        0.0 => (0.0, 1.0),
        90.0 => (1.0, 0.0),
        180.0 => (0.0, -1.0),
        270.0 => (-1.0, 0.0),
        other => other.to_radians().sin_cos(),
    }
}

fn assembly_bounds_center(assembly: &EvaluatedAssembly) -> Result<[f64; 3], DomainError> {
    if assembly.occurrences().is_empty() {
        return Err(proj_err(
            "assembly",
            "at least one visible evaluated occurrence",
        ));
    }
    let mut sum = [0.0; 3];
    for occ in assembly.occurrences() {
        let local = occ.part.bounds_center()?;
        let world = apply_mat4(&occ.world_transform, local);
        for axis in 0..3 {
            sum[axis] += world[axis];
        }
    }
    let n = assembly.occurrences().len() as f64;
    Ok([sum[0] / n, sum[1] / n, sum[2] / n])
}

fn world_to_local_frame(frame: DrawingProjectionFrame, m: &[f64; 16]) -> DrawingProjectionFrame {
    let t = [m[3], m[7], m[11]];
    let rel = [
        frame.origin[0] - t[0],
        frame.origin[1] - t[1],
        frame.origin[2] - t[2],
    ];
    DrawingProjectionFrame {
        origin: mul_rot_transpose(m, rel),
        normal: normalize3(mul_rot_transpose(m, frame.normal)),
        x_direction: normalize3(mul_rot_transpose(m, frame.x_direction)),
    }
}

fn apply_mat4(m: &[f64; 16], p: [f64; 3]) -> [f64; 3] {
    [
        m[0] * p[0] + m[1] * p[1] + m[2] * p[2] + m[3],
        m[4] * p[0] + m[5] * p[1] + m[6] * p[2] + m[7],
        m[8] * p[0] + m[9] * p[1] + m[10] * p[2] + m[11],
    ]
}

fn mul_rot_transpose(m: &[f64; 16], v: [f64; 3]) -> [f64; 3] {
    [
        m[0] * v[0] + m[4] * v[1] + m[8] * v[2],
        m[1] * v[0] + m[5] * v[1] + m[9] * v[2],
        m[2] * v[0] + m[6] * v[1] + m[10] * v[2],
    ]
}

fn normalize3(v: [f64; 3]) -> [f64; 3] {
    let len = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    if len <= NORM_EPS {
        [0.0, 0.0, 1.0]
    } else {
        [v[0] / len, v[1] / len, v[2] / len]
    }
}

fn proj_err(subject: &str, detail: impl std::fmt::Display) -> DomainError {
    DomainError::Validation {
        subject: format!("drawing.projection.{subject}"),
        expected: detail.to_string(),
    }
}

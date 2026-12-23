// SPDX-License-Identifier: GPL-2.0-only
//! Exact HLR drawing view projection over immutable `EvaluatedPart` and `EvaluatedAssembly` snapshots.

use crate::{codec::SavedDrawingLine, model::DrawingBaseViewDefinition};
use oblikovati_api::types::{
    BASE_VIEW_BACK, BASE_VIEW_BOTTOM, BASE_VIEW_FRONT, BASE_VIEW_ISO, BASE_VIEW_LEFT,
    BASE_VIEW_RIGHT, BASE_VIEW_TOP, BaseViewOrientation, DrawingViewStyle, FROM_BASE_VIEW_STYLE,
    HIDDEN_LINE_REMOVED_VIEW_STYLE, HIDDEN_LINE_VIEW_STYLE, SHADED_HIDDEN_LINE_VIEW_STYLE,
    SHADED_VIEW_STYLE, WIREFRAME_VIEW_STYLE,
};
use oblikovati_assembly::EvaluatedAssembly;
use oblikovati_foundation::{DomainError, PlanarCurve};
use oblikovati_part::{DrawingProjectionFrame, EvaluatedPart, FeatureEvaluationStatus};

/// One exact curve of a view in sheet millimetres; `hidden` selects the dashed line type.
#[derive(Clone, Debug, PartialEq)]
pub struct SheetCurve {
    pub curve: PlanarCurve,
    pub hidden: bool,
}

/// Output of projecting an [`EvaluatedPart`] or [`EvaluatedAssembly`] into sheet millimetres.
#[derive(Clone, Debug, PartialEq)]
pub struct ProjectedDrawingView {
    pub visible_count: usize,
    pub hidden_count: usize,
    /// The exact curves: dimensions and the export read these.
    pub curves: Vec<SheetCurve>,
    /// The points of `curves` for the display and for the saved view.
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
        let [vis, hid] = part.hlr_curves(frame, deflection)?;
        build_projected_view(view, &vis, &hid)
    }

    /// Project every visible occurrence of an [`EvaluatedAssembly`] through one shared HLR engine.
    pub fn project_assembly(
        view: &DrawingBaseViewDefinition,
        assembly: &EvaluatedAssembly,
    ) -> Result<ProjectedDrawingView, DomainError> {
        validate_view_placement(view)?;
        let instances = collect_assembly_instances(assembly)?;
        let origin = EvaluatedPart::transformed_bounds_center(&instances)?;
        let world_frame = view_frame(view, origin)?;
        let deflection = crate::DISPLAY_MESH.chord_error / view.scale / 10.0;
        let [vis, hid] =
            EvaluatedPart::transformed_hlr_curves(&instances, world_frame, deflection)?;
        build_projected_view(view, &vis, &hid)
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

fn collect_assembly_instances(
    assembly: &EvaluatedAssembly,
) -> Result<Vec<(&EvaluatedPart, [f64; 16])>, DomainError> {
    if assembly.occurrences().is_empty() {
        return Err(proj_err(
            "assembly",
            "at least one visible evaluated occurrence",
        ));
    }
    let mut instances = Vec::with_capacity(assembly.occurrences().len());
    for occ in assembly.occurrences() {
        require_part_healthy(&occ.part)?;
        instances.push((occ.part.as_ref(), occ.world_transform));
    }
    Ok(instances)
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
    visible: &[PlanarCurve],
    hidden: &[PlanarCurve],
) -> Result<ProjectedDrawingView, DomainError> {
    let mut curves = place_on_sheet(visible, false, view);
    if style_includes_hidden(view.style)? {
        curves.extend(place_on_sheet(
            hidden,
            view.style != WIREFRAME_VIEW_STYLE,
            view,
        ));
    }
    Ok(ProjectedDrawingView {
        visible_count: visible.len(),
        hidden_count: hidden.len(),
        lines: curves.iter().map(display_line).collect(),
        curves,
    })
}

fn display_line(placed: &SheetCurve) -> SavedDrawingLine {
    SavedDrawingLine {
        points: placed.curve.display_points(crate::DISPLAY_MESH.chord_error),
        hidden: placed.hidden,
    }
}

fn place_on_sheet(
    curves: &[PlanarCurve],
    hidden: bool,
    view: &DrawingBaseViewDefinition,
) -> Vec<SheetCurve> {
    let rotation = sheet_rotation(view.rotation_deg);
    let place = |curve: &PlanarCurve| {
        let curve = curve.map_similar(|point| sheet_point(point, view, rotation));
        SheetCurve { curve, hidden }
    };
    curves.iter().map(place).collect()
}

/// Model centimetres in the view plane to sheet millimetres; the y axis of the sheet points down.
fn sheet_point(
    point: [f64; 2],
    view: &DrawingBaseViewDefinition,
    (sin, cos): (f64, f64),
) -> [f64; 2] {
    let [x, y] = [point[0] * view.scale * 10.0, -point[1] * view.scale * 10.0];
    [
        view.center_x_mm + (x * cos - y * sin),
        view.center_y_mm + (x * sin + y * cos),
    ]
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

fn proj_err(subject: &str, detail: impl std::fmt::Display) -> DomainError {
    DomainError::Validation {
        subject: format!("drawing.projection.{subject}"),
        expected: detail.to_string(),
    }
}

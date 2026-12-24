// SPDX-License-Identifier: GPL-2.0-only
//! Exact HLR drawing view projection over immutable `EvaluatedPart` and `EvaluatedAssembly` snapshots.

use crate::{
    codec::SavedDrawingLine, model::DrawingBaseViewDefinition, presentation::SheetPresenter,
};
use oblikovati_api::types::{
    DrawingViewStyle, FROM_BASE_VIEW_STYLE, HIDDEN_LINE_REMOVED_VIEW_STYLE, HIDDEN_LINE_VIEW_STYLE,
    SHADED_HIDDEN_LINE_VIEW_STYLE, SHADED_VIEW_STYLE, WIREFRAME_VIEW_STYLE,
};
use oblikovati_assembly::EvaluatedAssembly;
use oblikovati_foundation::{Defect, DomainError, PlanarCurve};
use oblikovati_part::{EvaluatedPart, FeatureEvaluationStatus};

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
    /// Hatching, crop and break-out outlines, and break symbols: they are not measurable.
    pub symbols: Vec<PlanarCurve>,
    /// The surfaces of a shaded view, the farthest first: a brightness from 0 to 1, and the corners
    /// of a convex polygon.
    pub fills: Vec<(f32, Vec<[f64; 2]>)>,
    /// The edits of the view that cannot be shown, each with its reason.
    pub defects: Vec<Defect>,
    /// The points of `curves` and `symbols` for the display and for the saved view.
    pub lines: Vec<SavedDrawingLine>,
}

/// Shared Bounded-Context Drawing HLR projection service over immutable evaluated snapshots.
#[derive(Clone, Copy, Debug, Default)]
pub struct DrawingProjectionService;

impl DrawingProjectionService {
    /// Show one view of a part without its sheet; a view that needs its parent is refused.
    pub fn project_part(
        view: &DrawingBaseViewDefinition,
        part: &EvaluatedPart,
    ) -> Result<ProjectedDrawingView, DomainError> {
        Self::project_part_on_sheet(std::slice::from_ref(view), view, part)
    }

    /// Show one view of an assembly without its sheet; a view that needs its parent is refused.
    pub fn project_assembly(
        view: &DrawingBaseViewDefinition,
        assembly: &EvaluatedAssembly,
    ) -> Result<ProjectedDrawingView, DomainError> {
        Self::project_assembly_on_sheet(std::slice::from_ref(view), view, assembly)
    }

    /// Show a part in `view` with all the edits of the view. `views` are the views of the sheet:
    /// a section, a detail, and a slice read the view that they come from.
    pub fn project_part_on_sheet(
        views: &[DrawingBaseViewDefinition],
        view: &DrawingBaseViewDefinition,
        part: &EvaluatedPart,
    ) -> Result<ProjectedDrawingView, DomainError> {
        require_part_healthy(part)?;
        project(views, view, vec![(part, IN_PLACE)])
    }

    /// Show all the visible occurrences of an assembly in `view`, as for a part.
    pub fn project_assembly_on_sheet(
        views: &[DrawingBaseViewDefinition],
        view: &DrawingBaseViewDefinition,
        assembly: &EvaluatedAssembly,
    ) -> Result<ProjectedDrawingView, DomainError> {
        project(views, view, collect_assembly_instances(assembly)?)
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

/// The place of a part that is the model of the drawing.
#[rustfmt::skip]
const IN_PLACE: [f64; 16] = [
    1.0, 0.0, 0.0, 0.0,
    0.0, 1.0, 0.0, 0.0,
    0.0, 0.0, 1.0, 0.0,
    0.0, 0.0, 0.0, 1.0,
];

fn project(
    views: &[DrawingBaseViewDefinition],
    view: &DrawingBaseViewDefinition,
    instances: Vec<(&EvaluatedPart, [f64; 16])>,
) -> Result<ProjectedDrawingView, DomainError> {
    validate_view_placement(view)?;
    SheetPresenter { views, instances }.present(view)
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

pub(crate) fn display_line(placed: &SheetCurve) -> SavedDrawingLine {
    SavedDrawingLine {
        points: placed.curve.display_points(crate::DISPLAY_MESH.chord_error),
        hidden: placed.hidden,
    }
}

pub(crate) fn style_includes_hidden(style: DrawingViewStyle) -> Result<bool, DomainError> {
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

pub(crate) fn proj_err(subject: &str, detail: impl std::fmt::Display) -> DomainError {
    DomainError::Validation {
        subject: format!("drawing.projection.{subject}"),
        expected: detail.to_string(),
    }
}

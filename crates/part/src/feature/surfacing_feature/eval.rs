// SPDX-License-Identifier: GPL-2.0-only
//! Geometric evaluation of first-class `SurfacingOperation` variants into `NurbsSurfacePatch`
//! or ADR-0044 `BrepBodyModel` (#4251, #4252, #4253, #4254, #4257, #4261).

use super::contour_sections::eval_sections_body;
use super::eval_ext::{eval_curve_3d_body, eval_curves_body};
use super::eval_helpers::build_subd_body_model;
use super::eval_mesh::{
    eval_edited_mesh_body, eval_faceted_mesh_body, is_legacy_gui_nurbs_to_mesh,
};
use super::eval_ops::unexpected_variant_err;
use super::eval_ops::{
    eval_deform_mesh_or_sculpt_op, eval_dressup, eval_extend_align, eval_fillet, eval_primary,
    eval_rebuild_fair,
};
use super::eval_ops_prim::{eval_body_only, eval_primitive_surface_op};
use super::eval_primitives::eval_primitive_body;
use super::network::eval_network;
use super::{
    MeshFeatureOptions, MeshToolInputs, SurfaceTrimTool, SurfacingCurveKind, SurfacingEvalOptions,
    SurfacingMeshKind, SurfacingOperation,
};
use crate::feature::non_parametric_base::BrepBodyModel;
use crate::surfacing::NurbsCurve3D;
use crate::surfacing::advanced_ops::offset_trimmed_sheet;
use crate::surfacing::align_rebuild::{align_curve_to_mirror, align_to_mirror, nearest_end};
use crate::surfacing::blend_curve::CurveEnd;
use crate::surfacing::fillets_blends::edge_roll::build_rolled_edge;
use crate::surfacing::object_change::ObjectChange;
use crate::surfacing::primary_surfaces::{NurbsSurfacePatch, PrimarySurfaceError};
use crate::surfacing::trim_extend::{
    ExtendMode, TrimKeepRegion, UntrimStages, trim_body_by_3d_curve, trim_body_by_plane,
    trim_body_with_uv_loop, trim_surface_by_3d_curve, trim_surface_by_plane,
    trim_surface_with_uv_loop, untrim_surface_stages,
};
use crate::surfacing::uv_directions::{UvChange, change_surface_uv};

impl SurfacingOperation {
    /// Evaluate this operation into its exact NURBS surface patch (for untrimmed single-patch ops).
    ///
    /// # Example
    /// ```ignore
    /// use oblikovati_part::feature::surfacing_feature::SurfacingOperation;
    /// let plane = SurfacingOperation::PrimitivePlane {
    ///     origin: [0.0, 0.0, 0.0],
    ///     u_axis: [1.0, 0.0, 0.0],
    ///     v_axis: [0.0, 1.0, 0.0],
    ///     width: 4.0,
    ///     height: 3.0,
    ///     degree: None,
    ///     spans: None,
    /// };
    /// let patch = plane.build_patch().expect("plane patch");
    /// assert!(patch.poles_u() >= 2);
    /// ```
    pub fn build_patch(&self) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
        self.build_patch_with_options(&SurfacingEvalOptions::default())
    }

    /// Evaluate this operation into an ADR-0044 `BrepBodyModel`.
    ///
    /// # Example
    /// ```ignore
    /// use oblikovati_part::feature::surfacing_feature::SurfacingOperation;
    /// let plane = SurfacingOperation::PrimitivePlane {
    ///     origin: [0.0, 0.0, 0.0],
    ///     u_axis: [1.0, 0.0, 0.0],
    ///     v_axis: [0.0, 1.0, 0.0],
    ///     width: 4.0,
    ///     height: 3.0,
    ///     degree: None,
    ///     spans: None,
    /// };
    /// let body = plane.build_body_model().expect("plane body");
    /// assert_eq!(body.faces.len(), 1);
    /// ```
    pub fn build_body_model(&self) -> Result<BrepBodyModel, String> {
        self.build_body_model_with_mesh_options(None)
    }

    /// Evaluate this operation into an ADR-0044 `BrepBodyModel` honoring optional [`MeshFeatureOptions`].
    ///
    /// # Example
    /// ```ignore
    /// use oblikovati_part::feature::surfacing_feature::{MeshFeatureOptions, SurfacingOperation};
    /// let plane = SurfacingOperation::PrimitivePlane {
    ///     origin: [0.0, 0.0, 0.0],
    ///     u_axis: [1.0, 0.0, 0.0],
    ///     v_axis: [0.0, 1.0, 0.0],
    ///     width: 4.0,
    ///     height: 3.0,
    ///     degree: None,
    ///     spans: None,
    /// };
    /// let body = plane
    ///     .build_body_model_with_mesh_options(Some(MeshFeatureOptions::default()))
    ///     .expect("plane body");
    /// assert_eq!(body.faces.len(), 1);
    /// ```
    pub fn build_body_model_with_mesh_options(
        &self,
        mesh_options: Option<MeshFeatureOptions>,
    ) -> Result<BrepBodyModel, String> {
        self.build_body_model_with_options(&SurfacingEvalOptions::from_mesh(mesh_options))
    }

    /// Evaluate this operation into its NURBS patch honoring [`SurfacingEvalOptions`].
    ///
    /// # Example
    /// ```ignore
    /// use oblikovati_part::feature::surfacing_feature::{
    ///     SurfacingEvalOptions, SurfacingOperation,
    /// };
    /// let plane = SurfacingOperation::PrimitivePlane {
    ///     origin: [0.0, 0.0, 0.0],
    ///     u_axis: [1.0, 0.0, 0.0],
    ///     v_axis: [0.0, 1.0, 0.0],
    ///     width: 4.0,
    ///     height: 3.0,
    ///     degree: None,
    ///     spans: None,
    /// };
    /// let patch = plane
    ///     .build_patch_with_options(&SurfacingEvalOptions::default())
    ///     .expect("plane patch");
    /// assert!(patch.poles_u() >= 2);
    /// ```
    pub fn build_patch_with_options(
        &self,
        opts: &SurfacingEvalOptions,
    ) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
        use SurfacingOperation::*;
        match self {
            Skin { .. } | Rail { .. } | Square { .. } | Revolve { .. } => eval_primary(self, opts),
            Network { .. } => eval_network(self),
            PrimitivePlane { .. }
            | PrimitiveSphere { .. }
            | PrimitiveTorus { .. }
            | PrimitiveCylinder { .. }
            | PrimitiveCone { .. } => eval_primitive_surface_op(self),
            SurfaceOffset { .. } | FreeformBlend { .. } | Flange { .. } => eval_dressup(self),
            SurfaceFillet { spec } => eval_fillet(spec),
            _ => eval_secondary_patch_op(self, opts),
        }
    }

    /// Evaluate this operation into a `BrepBodyModel` honoring [`SurfacingEvalOptions`].
    ///
    /// # Example
    /// ```ignore
    /// use oblikovati_part::feature::surfacing_feature::{SurfacingEvalOptions, SurfacingOperation};
    /// fn run(op: &SurfacingOperation) { let _ = op.build_body_model_with_options(&SurfacingEvalOptions::default()); }
    /// ```
    pub fn build_body_model_with_options(
        &self,
        opts: &SurfacingEvalOptions,
    ) -> Result<BrepBodyModel, String> {
        if let Some(res) = eval_primitive_body(self) {
            return res;
        }
        if let Some(res) = self.eval_special_body(opts.mesh_options) {
            return res;
        }
        self.build_patch_with_options(opts)
            .map(|patch| match self.is_periodic() {
                true => patch.to_periodic_body_model(),
                false => patch.to_brep_body_model(),
            })
            .map_err(|cause| cause.to_string())
    }

    /// Return `true` when this operation edits/deforms an existing body in place rather than
    /// creating a new independent body (#4250, #4253, #4254, #4258, #4259).
    ///
    /// # Example
    /// ```ignore
    /// use oblikovati_part::feature::surfacing_feature::SurfacingOperation;
    /// let plane = SurfacingOperation::PrimitivePlane {
    ///     origin: [0.0, 0.0, 0.0],
    ///     u_axis: [1.0, 0.0, 0.0],
    ///     v_axis: [0.0, 1.0, 0.0],
    ///     width: 4.0,
    ///     height: 3.0,
    ///     degree: None,
    ///     spans: None,
    /// };
    /// assert!(!plane.is_in_place_edit());
    /// ```
    pub fn is_in_place_edit(&self) -> bool {
        match self {
            Self::TrimSurface { .. }
            | Self::UntrimSurface { .. }
            | Self::AlignSurface { .. }
            | Self::RebuildSurface { .. }
            | Self::FairSurface { .. }
            | Self::ReverseUv { .. }
            | Self::SymmetryPlaneAlign { .. }
            | Self::SymmetryAlignCurve { .. }
            | Self::SubdSurface { .. }
            | Self::DeformSurface { .. }
            | Self::CvSculpt { .. } => true,
            // Without a merge the extension is a surface of its own, and its source stays.
            Self::ExtendSurface { merge, mode, .. } => *merge || *mode == ExtendMode::Merge,
            Self::Curve3D { kind, .. } => is_in_place_curve(*kind),
            Self::MeshSurface { kind, .. } => kind.is_in_place(),
            _ => matches!(self, Self::ScaledObject { .. } | Self::CurvePieces { .. }),
        }
    }

    /// A turn without a start and an end.
    fn is_periodic(&self) -> bool {
        matches!(self, Self::Revolve { turn: Some(turn), .. } if turn.periodic)
    }

    fn eval_special_body(
        &self,
        mesh_options: Option<MeshFeatureOptions>,
    ) -> Option<Result<BrepBodyModel, String>> {
        self.try_eval_trim_or_untrim_body()
            .or_else(|| self.try_eval_trimmed_offset_body())
            .or_else(|| self.try_eval_subd_body())
            .or_else(|| self.try_eval_curve_or_faceted_mesh_body(mesh_options))
    }

    fn try_eval_trim_or_untrim_body(&self) -> Option<Result<BrepBodyModel, String>> {
        match self {
            Self::TrimSurface {
                base_surface: s,
                base_body: b,
                tool,
                keep,
            } => Some(eval_trim_body(s, b.as_deref(), tool, *keep)),
            Self::UntrimSurface {
                body,
                face_index,
                last_only,
            } => Some(eval_untrim_body(body, *face_index, *last_only)),
            _ => None,
        }
    }

    fn try_eval_trimmed_offset_body(&self) -> Option<Result<BrepBodyModel, String>> {
        match self {
            Self::SurfaceOffset {
                base_body: Some(sheet),
                distance,
                recipe,
                ..
            } if !recipe.full_surface => Some(offset_trimmed_sheet(sheet, *distance, recipe)),
            Self::PlacedCopy { body, placement } => Some(placement.place(body)),
            Self::RolledEdge { spec } => Some(build_rolled_edge(spec)),
            _ => self.try_scaled_body(),
        }
    }

    fn try_scaled_body(&self) -> Option<Result<BrepBodyModel, String>> {
        let Self::ScaledObject {
            body,
            placement,
            pivot,
            rotate_pivot,
            axes,
        } = self
        else {
            return None;
        };
        let pivots = [rotate_pivot.unwrap_or(*pivot), *pivot];
        Some(ObjectChange::new(placement, pivots, axes.as_ref()).apply(body))
    }

    fn try_eval_subd_body(&self) -> Option<Result<BrepBodyModel, String>> {
        let Self::SubdSurface {
            vertices,
            faces,
            subdiv_levels,
            edge_creases,
            vertex_creases,
        } = self
        else {
            return None;
        };
        Some(build_subd_body_model(
            vertices,
            faces,
            *subdiv_levels,
            edge_creases,
            vertex_creases,
        ))
    }

    /// The curve that a Symmetry Plane Align makes, and its aligned end. `None` for another tool.
    pub(crate) fn mirror_aligned_curve(&self) -> Option<Result<(NurbsCurve3D, CurveEnd), String>> {
        let Self::SymmetryAlignCurve {
            base_curve,
            end,
            align,
        } = self
        else {
            return None;
        };
        let end = end.unwrap_or_else(|| nearest_end(base_curve, &align.plane));
        let aligned = align_curve_to_mirror(base_curve, end, align);
        Some(aligned.map(|curve| (curve, end)))
    }

    fn mirror_aligned_body(&self) -> Option<Result<BrepBodyModel, String>> {
        let aligned = self.mirror_aligned_curve()?;
        Some(aligned.and_then(|(curve, _)| eval_curve_3d_body(&curve)))
    }

    fn try_eval_curve_or_faceted_mesh_body(
        &self,
        mesh_options: Option<MeshFeatureOptions>,
    ) -> Option<Result<BrepBodyModel, String>> {
        match self {
            Self::Curve3D { curve, .. } | Self::CurveOnSurface { curve, .. } => {
                Some(eval_curve_3d_body(curve))
            }
            Self::ContourSections { curves, .. } => Some(eval_sections_body(curves)),
            Self::ProjectedCurves { curves, .. } | Self::CurvePieces { curves, .. } => {
                Some(eval_curves_body(curves))
            }
            Self::SymmetryAlignCurve { .. } => self.mirror_aligned_body(),
            Self::MeshSurface { .. } => self.mesh_body(mesh_options),
            _ => None,
        }
    }

    fn mesh_body(
        &self,
        mesh_options: Option<MeshFeatureOptions>,
    ) -> Option<Result<BrepBodyModel, String>> {
        let Self::MeshSurface {
            kind,
            mesh,
            iterations,
            factor,
            inputs,
        } = self
        else {
            return None;
        };
        let numbers = (*iterations, *factor);
        eval_mesh_surface_body(*kind, mesh, numbers, inputs, mesh_options)
    }
}

fn eval_untrim_body(
    body: &BrepBodyModel,
    face_index: usize,
    last_only: bool,
) -> Result<BrepBodyModel, String> {
    let stages = if last_only {
        UntrimStages::Last
    } else {
        UntrimStages::All
    };
    untrim_surface_stages(body, face_index, stages).map_err(|e| e.to_string())
}

fn eval_mesh_surface_body(
    kind: SurfacingMeshKind,
    mesh: &crate::surfacing::mesh::TriangleMesh,
    numbers: (u32, f64),
    inputs: &MeshToolInputs,
    mesh_options: Option<MeshFeatureOptions>,
) -> Option<Result<BrepBodyModel, String>> {
    if kind == SurfacingMeshKind::NurbsToMesh
        && !is_legacy_gui_nurbs_to_mesh(mesh_options, numbers.1)
    {
        return Some(eval_faceted_mesh_body(
            mesh,
            mesh_options.is_some_and(|o| o.solid),
        ));
    }
    if mesh_options.is_some() && kind.is_in_place() {
        return Some(eval_edited_mesh_body(kind, mesh, numbers, inputs));
    }
    None
}

fn eval_secondary_patch_op(
    op: &SurfacingOperation,
    opts: &SurfacingEvalOptions,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    use SurfacingOperation::*;
    match op {
        ExtendSurface { .. } | AlignSurface { .. } => eval_extend_align(op),
        RebuildSurface { .. } | FairSurface { .. } => eval_rebuild_fair(op),
        SymmetryPlaneAlign { .. } | ReverseUv { .. } => eval_direction_op(op),
        DeformSurface { .. } | MeshSurface { .. } | CvSculpt { .. } => {
            eval_deform_mesh_or_sculpt_op(op, opts.mesh_options)
        }
        _ => eval_body_only(op),
    }
}

fn eval_direction_op(op: &SurfacingOperation) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    match op {
        SurfacingOperation::SymmetryPlaneAlign {
            base_surface,
            align,
        } => align_to_mirror(base_surface, align).map_err(PrimarySurfaceError::InvalidInput),
        SurfacingOperation::ReverseUv {
            base_surface,
            change,
        } => reversed_patch(base_surface, *change),
        _ => unexpected_variant_err("symmetry align/reverse UV"),
    }
}

fn reversed_patch(
    source: &NurbsSurfacePatch,
    change: UvChange,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    let mut surface = source.to_bspline_surface_model();
    change_surface_uv(&mut surface, change).map_err(PrimarySurfaceError::InvalidInput)?;
    NurbsSurfacePatch::from_bspline_surface_model(&surface)
}

fn eval_trim_body(
    base: &NurbsSurfacePatch,
    base_body: Option<&BrepBodyModel>,
    tool: &SurfaceTrimTool,
    keep: TrimKeepRegion,
) -> Result<BrepBodyModel, String> {
    if let Some(body) = base_body {
        return eval_trim_existing_body(body, tool, keep);
    }
    let res = match tool {
        SurfaceTrimTool::UvLoop { uv_loop } => trim_surface_with_uv_loop(base, uv_loop, keep),
        SurfaceTrimTool::Curve3D { curve, direction } => {
            trim_surface_by_3d_curve(base, curve, *direction, keep)
        }
        SurfaceTrimTool::Plane { origin, normal } => {
            trim_surface_by_plane(base, *origin, *normal, keep)
        }
    };
    res.map_err(|e| e.to_string())
}

fn eval_trim_existing_body(
    body: &BrepBodyModel,
    tool: &SurfaceTrimTool,
    keep: TrimKeepRegion,
) -> Result<BrepBodyModel, String> {
    match tool {
        SurfaceTrimTool::UvLoop { uv_loop } => trim_body_with_uv_loop(body, uv_loop, keep),
        SurfaceTrimTool::Curve3D { curve, direction } => {
            trim_body_by_3d_curve(body, curve, *direction, keep)
        }
        SurfaceTrimTool::Plane { origin, normal } => {
            trim_body_by_plane(body, *origin, *normal, keep)
        }
    }
    .map_err(|e| e.to_string())
}

fn is_in_place_curve(kind: SurfacingCurveKind) -> bool {
    matches!(
        kind,
        SurfacingCurveKind::ReverseCurve
            | SurfacingCurveKind::RebuildCurve
            | SurfacingCurveKind::FairCurve
            | SurfacingCurveKind::PlanarizeCurve
            | SurfacingCurveKind::TrimmedCurve
            | SurfacingCurveKind::ExtendedCurve
            | SurfacingCurveKind::StretchedCurve
            | SurfacingCurveKind::FittedCurve
            | SurfacingCurveKind::RailedCurve
            | SurfacingCurveKind::ProjectedTangent
    )
}

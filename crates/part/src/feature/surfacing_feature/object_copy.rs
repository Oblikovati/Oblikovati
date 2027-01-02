// SPDX-License-Identifier: GPL-2.0-only
//! A copy or an instance of a surface or a curve at a place of its own (#4405).
//!
//! A copy has the geometry of its source and no reference to it, thus it stays when the source
//! changes or goes away. An instance has a reference, and reads its source again.
use super::{
    SurfacingCurveKind, SurfacingFeatureDefinition, SurfacingGeometryRef, SurfacingOperation,
    inputs_resolve::{feature_prefix_slice, resolve_surface_body_ref_before},
    live_inputs::nurbs_from_bspline_curve,
    replacement_chain::{ChainEnd, follow_surfacing_chain},
    resolve::ResolveCtx,
};
use crate::{
    feature::{
        AuthoredFeature, FeatureId,
        non_parametric_base::{BrepBodyModel, BsplineCurveModel},
        work_geometry::WorkGeometryDefinition,
    },
    history::DocumentSnapshot,
    surfacing::{NurbsCurve3D, object_placement::ObjectPlacement},
};

impl SurfacingFeatureDefinition {
    /// Whether this feature shows the geometry of another feature at a place of its own.
    ///
    /// # Example
    /// `let kind = if definition.is_instance() { "instance" } else { "surfacing" };`
    pub fn is_instance(&self) -> bool {
        let is_placed = matches!(self.operation(), SurfacingOperation::PlacedCopy { .. });
        is_placed && !self.input_refs().body_refs.is_empty()
    }
}

impl SurfacingOperation {
    /// The curve that this operation makes, for a tool that reads a curve. `None` for a surface
    /// and for several curves.
    ///
    /// # Example
    /// `let curve = operation.single_curve().transpose()?;`
    pub(crate) fn single_curve(&self) -> Option<Result<NurbsCurve3D, String>> {
        match self {
            Self::Curve3D { curve, .. } => Some(Ok(curve.clone())),
            Self::SymmetryAlignCurve { .. } => {
                let aligned = self.mirror_aligned_curve()?;
                Some(aligned.map(|(curve, _)| curve))
            }
            Self::PlacedCopy { body, .. } | Self::ScaledObject { body, .. } => {
                only_spline(body)?;
                let placed = self.build_body_model();
                Some(placed.and_then(|body| body_curve(&body)))
            }
            _ => None,
        }
    }
}

/// The NURBS curve of a body that is one curve.
fn only_spline(body: &BrepBodyModel) -> Option<&BsplineCurveModel> {
    match (body.faces.as_slice(), body.edges.as_slice()) {
        ([], [edge]) => edge.curve.bspline.as_ref(),
        _ => None,
    }
}

fn body_curve(body: &BrepBodyModel) -> Result<NurbsCurve3D, String> {
    let spline = only_spline(body).ok_or("a changed curve: expected one NURBS curve")?;
    nurbs_from_bspline_curve(spline)
}

/// The full body of `source`: each face with its trims, or each curve.
///
/// # Example
/// `let body = object_body(&snapshot, &reference, None)?;`
pub(crate) fn object_body(
    snapshot: &DocumentSnapshot,
    source: &SurfacingGeometryRef,
    before: Option<FeatureId>,
) -> Result<BrepBodyModel, String> {
    let slice = feature_prefix_slice(snapshot, before);
    let id = source.bound_feature_id();
    let start = slice.iter().position(|record| Some(record.id()) == id);
    let start = start.ok_or_else(|| format!("the source {source:?} of the copy: not found"))?;
    if let Some(end) = follow_surfacing_chain(snapshot, slice, start, source) {
        return surfacing_body(snapshot, &end);
    }
    if let Some(body) = complete_body(snapshot, &slice[start]) {
        return Ok(body.clone());
    }
    let (surface, body) = resolve_surface_body_ref_before(snapshot, source, before)?;
    Ok(body.unwrap_or_else(|| surface.to_brep_body_model()))
}

/// The body of a feature that is not a surfacing operation. A base feature keeps all its faces; the
/// resolver of a surface gives only one of them.
fn complete_body<'a>(
    snapshot: &'a DocumentSnapshot,
    record: &'a AuthoredFeature<WorkGeometryDefinition>,
) -> Option<&'a BrepBodyModel> {
    let sheet = snapshot.live_inputs.sheet(record.id());
    sheet.or_else(|| match record.definition() {
        WorkGeometryDefinition::NonParametricBase(base) => Some(base.body_definition()),
        _ => None,
    })
}

fn surfacing_body(
    snapshot: &DocumentSnapshot,
    end: &ChainEnd<'_>,
) -> Result<BrepBodyModel, String> {
    let made_by = Some(end.record.id());
    if let Some(role) = end.role {
        let side = end.definition.side_output(role, snapshot, made_by)?;
        return side.operation.build_body_model();
    }
    let resolved = end.definition.resolve_full_with_snapshot(snapshot, made_by);
    let resolved = resolved.unwrap_or_else(|_| end.definition.resolve());
    resolved.build_body()
}

/// The operation that makes an independent copy of `body` at `placement`. The copy of one curve is
/// a curve with control vertices, as the curve tools make it.
///
/// # Example
/// `let operation = copy_operation(body, ObjectPlacement::default())?;`
pub(crate) fn copy_operation(
    body: BrepBodyModel,
    placement: ObjectPlacement,
) -> Result<SurfacingOperation, String> {
    if only_spline(&body).is_some() {
        return Ok(SurfacingOperation::Curve3D {
            kind: SurfacingCurveKind::CvCurve,
            curve: body_curve(&placement.place(&body)?)?,
        });
    }
    Ok(SurfacingOperation::PlacedCopy {
        body: Box::new(body),
        placement,
    })
}

/// Read the source of an instance again. A copy has no reference, and keeps its geometry.
pub(super) fn refresh_instance(
    body: &mut BrepBodyModel,
    ctx: &ResolveCtx<'_>,
) -> Result<(), String> {
    if let Some(source) = ctx.first_surf_ref() {
        *body = object_body(ctx.snapshot, source, ctx.self_id)?;
    }
    Ok(())
}

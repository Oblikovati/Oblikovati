// SPDX-License-Identifier: GPL-2.0-only
//! The trimmed surface that a trim, an untrim, or a mesh tool reads from its source.
//!
//! The body of the source can have other surfaces. They are not an input of the tool, because they
//! stay in their body (#4405).
use super::{
    ResolvedSurfacingFeature, SurfaceTrimTool, SurfacingFeatureDefinition, SurfacingGeometryRef,
    SurfacingOperation,
    inputs_resolve::{resolve_surface_body_ref_before, resolve_work_plane_ref},
    resolve::{ResolveCtx, refresh_single_curve, refresh_single_surface},
    resolve_offset::selected_face,
};
use crate::{
    feature::{FeatureId, non_parametric_base::BrepBodyModel},
    history::DocumentSnapshot,
    surfacing::{
        advanced_ops::{refuse_trimmed_side, surface_parts, with_trims_of},
        fillets_blends::SurfaceFilletSpec,
        primary_surfaces::{NurbsSurfacePatch, PrimarySurfaceError},
        symmetry::{SurfaceBoundaryEdge, SymmetryPlane},
        uv_directions::{UvChange, change_uv_directions, edge_numbers_before},
    },
};

/// The surface of `source`, and the parts of it with the place of the selected one when the source
/// has a trim. `place` selects the part in a body that has only this surface.
pub(super) fn surface_and_parts(
    snapshot: &DocumentSnapshot,
    source: &SurfacingGeometryRef,
    before: Option<FeatureId>,
    place: usize,
) -> Result<(NurbsSurfacePatch, Option<(BrepBodyModel, usize)>), String> {
    let (surface, body) = resolve_surface_body_ref_before(snapshot, source, before)?;
    let Some(body) = body else {
        return Ok((surface, None));
    };
    let first = body.faces.first().map(|face| &face.surface);
    if body.faces.iter().all(|face| Some(&face.surface) == first) {
        return Ok((surface, Some((body, place))));
    }
    let selected = selected_face(snapshot, source, before, (&surface, &body))?;
    let parts = surface_parts(&body, selected)?;
    Ok((surface, Some(parts)))
}

/// An operation, and the parts of the surface that it changes when they have trims.
pub(super) type EditedSurface = (SurfacingOperation, Option<BrepBodyModel>);

impl SurfacingFeatureDefinition {
    /// The operation, and the parts of the trimmed surface that it changes in place.
    pub(super) fn resolve_with_trims(
        &self,
        part: &DocumentSnapshot,
        self_id: Option<FeatureId>,
    ) -> Result<EditedSurface, String> {
        let op = match (self.recipe.detach, self.recipe.attach) {
            (Some(detach), _) => self.detached_pieces(detach, part, self_id)?.remove(0),
            (None, Some(attach)) => self.attached_sources(attach, part, self_id)?,
            (None, None) => return self.refreshed_operation(part, self_id),
        };
        Ok((op, None))
    }
}

impl ResolveCtx<'_> {
    /// The surface that the feature changes. Its trims go to the result (#4405).
    pub(super) fn edited_surface(
        &self,
        source: &SurfacingGeometryRef,
    ) -> Result<NurbsSurfacePatch, String> {
        let (surface, parts) = surface_and_parts(self.snapshot, source, self.self_id, 0)?;
        self.trims.replace(parts.map(|(body, _)| body));
        Ok(surface)
    }
}

impl ResolvedSurfacingFeature {
    /// The surface of this feature, for an operation that makes one surface without a trim.
    pub(crate) fn build_patch(&self) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
        let options = self.eval_options();
        self.operation.build_patch_with_options(&options)
    }

    /// The body of this feature. An edit of a trimmed surface keeps the trims.
    pub(crate) fn build_body(&self) -> Result<BrepBodyModel, String> {
        // The old trims do not fit a surface with other directions, thus they change with it.
        if let (SurfacingOperation::ReverseUv { change, .. }, Some(parts)) =
            (&self.operation, &self.trims)
        {
            let mut changed = parts.clone();
            change_uv_directions(&mut changed, *change)?;
            return Ok(changed);
        }
        let options = self.eval_options();
        let body = self.checked.take_or_build(&self.operation, &options)?;
        let Some(parts) = &self.trims else {
            return Ok(body);
        };
        // An alignment moves one side. That side must be in the surface.
        if let Some(side) = self.moved_side() {
            refuse_trimmed_side(parts, side)?;
        }
        with_trims_of(body, parts)
    }

    fn moved_side(&self) -> Option<SurfaceBoundaryEdge> {
        match &self.operation {
            SurfacingOperation::AlignSurface { slave_edge, .. } => Some(*slave_edge),
            SurfacingOperation::SymmetryPlaneAlign {
                base_surface,
                align,
            } => Some(align.side_of(base_surface)),
            _ => None,
        }
    }
}

/// Read the two surfaces and the contact line of a fillet again.
pub(super) fn refresh_fillet(
    spec: &mut SurfaceFilletSpec,
    ctx: &ResolveCtx<'_>,
) -> Result<(), String> {
    ctx.resolve_surface_pair(&mut spec.surface_a, &mut spec.surface_b)?;
    if let Some(contact) = &mut spec.contact {
        contact.curves = ctx.resolve_curves()?;
    }
    Ok(())
}

/// Read the surface or the curve of a Symmetry Plane Align and its plane again. `false` for another
/// operation.
pub(super) fn refresh_symmetry_align(
    op: &mut SurfacingOperation,
    ctx: &ResolveCtx<'_>,
) -> Result<bool, String> {
    use SurfacingOperation::{SymmetryAlignCurve, SymmetryPlaneAlign};
    match op {
        SymmetryPlaneAlign { base_surface, .. } => refresh_single_surface(base_surface, ctx)?,
        SymmetryAlignCurve { base_curve, .. } => refresh_single_curve(base_curve, ctx)?,
        _ => return Ok(false),
    }
    if let SymmetryPlaneAlign { align, .. } | SymmetryAlignCurve { align, .. } = op {
        refresh_symmetry_plane(&mut align.plane, ctx)?;
    }
    Ok(true)
}

/// The plane follows its work plane.
fn refresh_symmetry_plane(plane: &mut SymmetryPlane, ctx: &ResolveCtx<'_>) -> Result<(), String> {
    if let Some(reference) = ctx.work_plane_ref() {
        let (origin, normal) = resolve_work_plane_ref(ctx.snapshot, reference)?;
        *plane = SymmetryPlane::new(origin, normal)?;
    }
    Ok(())
}

impl ResolvedSurfacingFeature {
    /// The number that each edge of `body` had in the source, when this feature gives the edges
    /// another sequence. A reference to an edge has its number (#4405).
    pub(crate) fn source_edge_numbers(&self, body: &BrepBodyModel) -> Option<Vec<usize>> {
        match &self.operation {
            SurfacingOperation::ReverseUv { change, .. } => {
                Some(edge_numbers_before(body, *change))
            }
            SurfacingOperation::ScaledObject { placement, .. } if placement.reverses_u() => {
                Some(edge_numbers_before(body, UvChange::ReverseU))
            }
            _ => None,
        }
    }
}

pub(super) fn refresh_untrimmed(
    body: &mut BrepBodyModel,
    face_index: &mut usize,
    ctx: &ResolveCtx<'_>,
) -> Result<(), String> {
    let Some(source) = ctx.first_surf_ref() else {
        return Ok(());
    };
    let (_, parts) = surface_and_parts(ctx.snapshot, source, ctx.self_id, *face_index)?;
    let parts = parts.ok_or_else(|| format!("surface {source:?} has no body: expected one"))?;
    (*body, *face_index) = parts;
    Ok(())
}

pub(super) fn refresh_trim_surface(
    base_surface: &mut NurbsSurfacePatch,
    base_body: &mut Option<Box<BrepBodyModel>>,
    tool: &mut SurfaceTrimTool,
    ctx: &ResolveCtx<'_>,
) -> Result<(), String> {
    if let Some(source) = ctx.first_surf_ref() {
        let (surface, parts) = surface_and_parts(ctx.snapshot, source, ctx.self_id, 0)?;
        *base_surface = surface;
        *base_body = parts.map(|(body, _)| Box::new(body));
    }
    refresh_trim_tool(tool, ctx)
}

fn refresh_trim_tool(tool: &mut SurfaceTrimTool, ctx: &ResolveCtx<'_>) -> Result<(), String> {
    match tool {
        SurfaceTrimTool::Curve3D { curve, .. } => refresh_single_curve(curve, ctx),
        SurfaceTrimTool::Plane { origin, normal } => refresh_plane(origin, normal, ctx),
        SurfaceTrimTool::UvLoop { .. } => Ok(()),
    }
}

fn refresh_plane(
    origin: &mut [f64; 3],
    normal: &mut [f64; 3],
    ctx: &ResolveCtx<'_>,
) -> Result<(), String> {
    let Some(wp) = ctx.work_plane_ref() else {
        return Ok(());
    };
    let (o, n) = resolve_work_plane_ref(ctx.snapshot, wp)?;
    *origin = o;
    *normal = n;
    Ok(())
}

/// The plane that the other side of a sculpt follows.
pub(super) fn refresh_symmetry(
    op: &mut SurfacingOperation,
    ctx: &ResolveCtx<'_>,
) -> Result<(), String> {
    match op {
        SurfacingOperation::CvSculpt {
            symmetry: Some(plane),
            ..
        } => refresh_plane(&mut plane.origin, &mut plane.normal, ctx),
        _ => Ok(()),
    }
}

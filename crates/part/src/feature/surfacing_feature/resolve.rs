// SPDX-License-Identifier: GPL-2.0-only
//! Dependency footprint (`reads()`), ID binding, and deterministic snapshot re-resolution
//! (including parametric expression evaluation) for `SurfacingFeatureDefinition`
//! (#4248, #4249, #4251, #4252, #4253, #4261).

pub use super::resolve_params::apply_parameter_expressions;

use super::inputs::{
    SurfacingGeometryRef, resolve_curve_ref_before, resolve_surface_body_ref_before,
    resolve_work_plane_ref,
};
use super::{
    SurfaceTrimTool, SurfacingCurveKind, SurfacingFeatureDefinition, SurfacingInputRefs,
    SurfacingOperation,
};
use crate::feature::{FeatureId, FeatureReadFootprint, FeatureReadKey};
use crate::history::DocumentSnapshot;
use crate::surfacing::curves::NurbsCurve3D;
use crate::surfacing::primary_surfaces::NurbsSurfacePatch;
use crate::surfacing::trim_extend::surface_plane_section_curve;
use std::collections::BTreeSet;

impl SurfacingFeatureDefinition {
    /// Upstream dependency footprint read by this surfacing feature (features, sketches, parameters).
    ///
    /// # Example
    /// ```ignore
    /// use oblikovati_part::feature::surfacing_feature::SurfacingFeatureDefinition;
    /// fn check_reads(def: &SurfacingFeatureDefinition) {
    ///     let _footprint = def.reads();
    /// }
    /// ```
    pub fn reads(&self) -> FeatureReadFootprint {
        let refs = &self.recipe.input_refs;
        let mut keys = BTreeSet::new();
        for r in refs
            .sketch_curve_refs
            .iter()
            .chain(&refs.body_refs)
            .chain(&refs.face_refs)
        {
            if let Some(fid) = r.bound_feature_id() {
                keys.insert(FeatureReadKey::Feature(fid));
            }
            if let Some(sid) = r.bound_sketch_id() {
                keys.insert(FeatureReadKey::Sketch(sid.0));
            }
        }
        for &pid in &refs.parameter_ids {
            keys.insert(FeatureReadKey::Parameter(pid));
        }
        FeatureReadFootprint::new(keys, false)
    }

    /// Return a copy of this definition with all `input_refs` bound to stable document IDs
    /// (`FeatureId`, `DocumentSketchId`, `ParameterId`) resolved from `snapshot`.
    ///
    /// # Example
    /// ```ignore
    /// use oblikovati_part::{feature::surfacing_feature::SurfacingFeatureDefinition, history::DocumentSnapshot};
    /// fn bind(def: SurfacingFeatureDefinition, snap: &DocumentSnapshot) -> SurfacingFeatureDefinition {
    ///     def.with_bound_ids(snap)
    /// }
    /// ```
    pub fn with_bound_ids(self, snapshot: &DocumentSnapshot) -> Self {
        let mut recipe = (*self.recipe).clone();
        recipe.input_refs.bind_ids(snapshot);
        Self {
            recipe: std::sync::Arc::new(recipe),
        }
    }

    /// Return the referenced upstream feature `FeatureId` whose body this feature supersedes
    /// in place, or `None` when not an in-place edit or when no ID is bound yet.
    ///
    /// # Example
    /// ```ignore
    /// use oblikovati_part::feature::surfacing_feature::SurfacingFeatureDefinition;
    /// fn target_id(def: &SurfacingFeatureDefinition) {
    ///     let _ = def.in_place_target_feature_id();
    /// }
    /// ```
    pub fn in_place_target_feature_id(&self) -> Option<FeatureId> {
        if !self.operation().is_in_place_edit() {
            return None;
        }
        self.in_place_target_ref()
            .and_then(SurfacingGeometryRef::bound_feature_id)
    }

    /// Return the referenced upstream feature name whose body this feature replaces in place,
    /// or `None` for creation operations and unreferenced standalone operations.
    ///
    /// # Example
    /// ```ignore
    /// use oblikovati_part::feature::surfacing_feature::SurfacingFeatureDefinition;
    /// fn target_name(def: &SurfacingFeatureDefinition) -> Option<&str> {
    ///     def.in_place_target_feature_name()
    /// }
    /// ```
    pub fn in_place_target_feature_name(&self) -> Option<&str> {
        if !self.operation().is_in_place_edit() {
            return None;
        }
        match self.in_place_target_ref()? {
            SurfacingGeometryRef::SurfaceBody { feature, .. }
            | SurfacingGeometryRef::ModelEdge { feature, .. } => Some(feature.as_str()),
            SurfacingGeometryRef::SketchCurve { .. } | SurfacingGeometryRef::WorkPlane { .. } => {
                None
            }
        }
    }

    fn in_place_target_ref(&self) -> Option<&SurfacingGeometryRef> {
        let refs = self.input_refs();
        let is_target_ref = |r: &&SurfacingGeometryRef| {
            matches!(
                r,
                SurfacingGeometryRef::SurfaceBody { .. } | SurfacingGeometryRef::ModelEdge { .. }
            )
        };
        if matches!(self.operation(), SurfacingOperation::AlignSurface { .. }) {
            return refs
                .body_refs
                .iter()
                .chain(&refs.face_refs)
                .filter(is_target_ref)
                .nth(1);
        }
        refs.body_refs
            .iter()
            .chain(&refs.face_refs)
            .chain(&refs.sketch_curve_refs)
            .find(is_target_ref)
    }

    /// Re-resolve referenced upstream curves, surfaces, work planes, and parameter expressions
    /// against `snapshot` (strictly before `self_id`) to produce an up-to-date `SurfacingOperation`.
    ///
    /// # Example
    /// ```ignore
    /// use oblikovati_part::{feature::surfacing_feature::SurfacingFeatureDefinition, history::DocumentSnapshot};
    /// fn replay(def: &SurfacingFeatureDefinition, snap: &DocumentSnapshot) {
    ///     let _ = def.resolve_with_snapshot(snap, None);
    /// }
    /// ```
    pub fn resolve_with_snapshot<S: crate::eval_source::PartEvalSource + ?Sized>(
        &self,
        snapshot: &S,
        self_id: Option<FeatureId>,
    ) -> Result<SurfacingOperation, String> {
        let part = snapshot.to_part_eval_snapshot();
        let mut op = self.recipe.operation.clone();
        let refs = &self.recipe.input_refs;
        if has_geometry_refs(refs) {
            let ctx = ResolveCtx {
                refs,
                snapshot: &part,
                self_id,
            };
            refresh_geometry_inputs(&mut op, &ctx)?;
        }
        if !refs.parameter_expressions.is_empty() {
            apply_parameter_expressions(&mut op, &refs.parameter_expressions, &part.parameters)?;
        }
        Ok(op)
    }
}

fn has_geometry_refs(refs: &SurfacingInputRefs) -> bool {
    !refs.sketch_curve_refs.is_empty() || !refs.body_refs.is_empty() || !refs.face_refs.is_empty()
}

struct ResolveCtx<'a> {
    refs: &'a SurfacingInputRefs,
    snapshot: &'a DocumentSnapshot,
    self_id: Option<FeatureId>,
}

impl<'a> ResolveCtx<'a> {
    fn first_surf_ref(&self) -> Option<&'a SurfacingGeometryRef> {
        self.refs
            .body_refs
            .first()
            .or_else(|| self.refs.face_refs.first())
    }

    fn two_surf_refs(
        &self,
    ) -> (
        Option<&'a SurfacingGeometryRef>,
        Option<&'a SurfacingGeometryRef>,
    ) {
        let mut iter = self
            .refs
            .body_refs
            .iter()
            .chain(&self.refs.face_refs)
            .filter(|r| matches!(r, SurfacingGeometryRef::SurfaceBody { .. }));
        (iter.next(), iter.next())
    }

    fn work_plane_ref(&self) -> Option<&'a SurfacingGeometryRef> {
        self.refs
            .face_refs
            .iter()
            .chain(&self.refs.body_refs)
            .chain(&self.refs.sketch_curve_refs)
            .find(|r| matches!(r, SurfacingGeometryRef::WorkPlane { .. }))
    }

    fn resolve_curves(&self) -> Result<Vec<NurbsCurve3D>, String> {
        self.refs
            .sketch_curve_refs
            .iter()
            .filter(|r| {
                matches!(
                    r,
                    SurfacingGeometryRef::SketchCurve { .. }
                        | SurfacingGeometryRef::ModelEdge { .. }
                )
            })
            .map(|r| resolve_curve_ref_before(self.snapshot, r, self.self_id))
            .collect()
    }

    fn first_curve(&self) -> Result<Option<NurbsCurve3D>, String> {
        Ok(self.resolve_curves()?.into_iter().next())
    }

    fn resolve_surface_pair(
        &self,
        a: &mut NurbsSurfacePatch,
        b: &mut NurbsSurfacePatch,
    ) -> Result<(), String> {
        let (ra, rb) = self.two_surf_refs();
        if let Some(r) = ra {
            *a = resolve_surface_body_ref_before(self.snapshot, r, self.self_id)?.0;
        }
        if let Some(r) = rb {
            *b = resolve_surface_body_ref_before(self.snapshot, r, self.self_id)?.0;
        }
        Ok(())
    }
}

fn refresh_geometry_inputs(
    op: &mut SurfacingOperation,
    ctx: &ResolveCtx<'_>,
) -> Result<(), String> {
    if refresh_primary_inputs(op, ctx)? {
        return Ok(());
    }
    if refresh_surface_op_inputs(op, ctx)? {
        return Ok(());
    }
    refresh_trim_or_curve_inputs(op, ctx)
}

fn refresh_primary_inputs(
    op: &mut SurfacingOperation,
    ctx: &ResolveCtx<'_>,
) -> Result<bool, String> {
    match op {
        SurfacingOperation::Skin { sections, .. } => refresh_skin_sections(sections, ctx)?,
        SurfacingOperation::Rail {
            profile,
            rail_1,
            rail_2,
            ..
        } => refresh_rail_curves(profile, rail_1, rail_2, ctx)?,
        SurfacingOperation::Square { c0, c1, d0, d1, .. } => {
            refresh_square_curves(c0, c1, d0, d1, ctx)?;
        }
        SurfacingOperation::Revolve { profile, .. } => refresh_single_curve(profile, ctx)?,
        SurfacingOperation::SetPlanar { boundary, .. } => refresh_single_curve(boundary, ctx)?,
        _ => return Ok(false),
    }
    Ok(true)
}

fn refresh_skin_sections(
    sections: &mut Vec<NurbsCurve3D>,
    ctx: &ResolveCtx<'_>,
) -> Result<(), String> {
    let resolved = ctx.resolve_curves()?;
    if !resolved.is_empty() {
        *sections = resolved;
    }
    Ok(())
}

fn refresh_rail_curves(
    profile: &mut NurbsCurve3D,
    rail_1: &mut NurbsCurve3D,
    rail_2: &mut Option<NurbsCurve3D>,
    ctx: &ResolveCtx<'_>,
) -> Result<(), String> {
    let resolved = ctx.resolve_curves()?;
    if let Some(c) = resolved.first() {
        *profile = c.clone();
    }
    if let Some(c) = resolved.get(1) {
        *rail_1 = c.clone();
    }
    if let Some(c) = resolved.get(2) {
        *rail_2 = Some(c.clone());
    }
    Ok(())
}

fn refresh_square_curves(
    c0: &mut NurbsCurve3D,
    c1: &mut NurbsCurve3D,
    d0: &mut NurbsCurve3D,
    d1: &mut NurbsCurve3D,
    ctx: &ResolveCtx<'_>,
) -> Result<(), String> {
    let resolved = ctx.resolve_curves()?;
    let targets = [c0, c1, d0, d1];
    for (dst, src) in targets.into_iter().zip(resolved.iter()) {
        *dst = src.clone();
    }
    Ok(())
}

fn refresh_single_curve(target: &mut NurbsCurve3D, ctx: &ResolveCtx<'_>) -> Result<(), String> {
    if let Some(c) = ctx.first_curve()? {
        *target = c;
    }
    Ok(())
}

fn refresh_surface_op_inputs(
    op: &mut SurfacingOperation,
    ctx: &ResolveCtx<'_>,
) -> Result<bool, String> {
    match op {
        SurfacingOperation::SurfaceOffset { base_surface, .. }
        | SurfacingOperation::ExtendSurface { base_surface, .. }
        | SurfacingOperation::RebuildSurface { base_surface, .. }
        | SurfacingOperation::FairSurface { base_surface, .. }
        | SurfacingOperation::DeformSurface { base_surface, .. }
        | SurfacingOperation::CvSculpt { base_surface, .. } => {
            refresh_single_surface(base_surface, ctx)?;
        }
        SurfacingOperation::Flange { spec } => refresh_single_surface(&mut spec.base_surface, ctx)?,
        _ => return refresh_surface_pair_op_inputs(op, ctx),
    }
    Ok(true)
}

fn refresh_surface_pair_op_inputs(
    op: &mut SurfacingOperation,
    ctx: &ResolveCtx<'_>,
) -> Result<bool, String> {
    match op {
        SurfacingOperation::SurfaceFillet { spec } => {
            ctx.resolve_surface_pair(&mut spec.surface_a, &mut spec.surface_b)?;
        }
        SurfacingOperation::FreeformBlend { spec } => {
            ctx.resolve_surface_pair(&mut spec.surface_a, &mut spec.surface_b)?;
        }
        SurfacingOperation::AlignSurface {
            master_surface,
            slave_surface,
            ..
        } => ctx.resolve_surface_pair(master_surface, slave_surface)?,
        _ => return Ok(false),
    }
    Ok(true)
}

fn refresh_single_surface(
    target: &mut NurbsSurfacePatch,
    ctx: &ResolveCtx<'_>,
) -> Result<(), String> {
    let Some(r) = ctx.first_surf_ref() else {
        return Ok(());
    };
    *target = resolve_surface_body_ref_before(ctx.snapshot, r, ctx.self_id)?.0;
    Ok(())
}

fn refresh_trim_or_curve_inputs(
    op: &mut SurfacingOperation,
    ctx: &ResolveCtx<'_>,
) -> Result<(), String> {
    match op {
        SurfacingOperation::TrimSurface {
            base_surface,
            base_body,
            tool,
            ..
        } => refresh_trim_surface(base_surface, base_body, tool, ctx),
        SurfacingOperation::Curve3D { kind, curve } => refresh_curve3d(*kind, curve, ctx),
        _ => Ok(()),
    }
}

fn refresh_trim_surface(
    base_surface: &mut NurbsSurfacePatch,
    base_body: &mut Option<Box<crate::feature::non_parametric_base::BrepBodyModel>>,
    tool: &mut SurfaceTrimTool,
    ctx: &ResolveCtx<'_>,
) -> Result<(), String> {
    if let Some(r) = ctx.first_surf_ref() {
        let (patch, prior_body) = resolve_surface_body_ref_before(ctx.snapshot, r, ctx.self_id)?;
        *base_surface = patch;
        *base_body = prior_body.map(Box::new);
    }
    refresh_trim_tool(tool, ctx)
}

fn refresh_trim_tool(tool: &mut SurfaceTrimTool, ctx: &ResolveCtx<'_>) -> Result<(), String> {
    match tool {
        SurfaceTrimTool::Curve3D { curve, .. } => refresh_single_curve(curve, ctx),
        SurfaceTrimTool::Plane { origin, normal } => refresh_trim_plane(origin, normal, ctx),
        SurfaceTrimTool::UvLoop { .. } => Ok(()),
    }
}

fn refresh_trim_plane(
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

fn refresh_curve3d(
    kind: SurfacingCurveKind,
    curve: &mut NurbsCurve3D,
    ctx: &ResolveCtx<'_>,
) -> Result<(), String> {
    match kind {
        SurfacingCurveKind::SectionCurve => refresh_section_curve(curve, ctx),
        SurfacingCurveKind::ReverseCurve => refresh_reversed_curve(curve, ctx),
        SurfacingCurveKind::CvCurve
        | SurfacingCurveKind::EditPointCurve
        | SurfacingCurveKind::KeypointCurve => refresh_single_curve(curve, ctx),
        _ => Ok(()),
    }
}

fn refresh_section_curve(curve: &mut NurbsCurve3D, ctx: &ResolveCtx<'_>) -> Result<(), String> {
    let (Some(surf_ref), Some(wp_ref)) = (ctx.first_surf_ref(), ctx.work_plane_ref()) else {
        return Ok(());
    };
    let (patch, _) = resolve_surface_body_ref_before(ctx.snapshot, surf_ref, ctx.self_id)?;
    let (origin, normal) = resolve_work_plane_ref(ctx.snapshot, wp_ref)?;
    *curve = surface_plane_section_curve(&patch, origin, normal, curve.degree.max(1), 25)
        .map_err(|e| e.to_string())?;
    Ok(())
}

fn refresh_reversed_curve(curve: &mut NurbsCurve3D, ctx: &ResolveCtx<'_>) -> Result<(), String> {
    let Some(c) = ctx.first_curve()? else {
        return Ok(());
    };
    *curve = crate::surfacing::curve_tools::reverse_curve(&c);
    Ok(())
}

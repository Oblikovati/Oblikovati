// SPDX-License-Identifier: GPL-2.0-only
//! Dependency footprint (`reads()`), ID binding, and deterministic snapshot re-resolution
//! (including parametric expression evaluation) for `SurfacingFeatureDefinition`
//! (#4248, #4249, #4251, #4252, #4253, #4261).

pub use super::resolve_params::apply_parameter_expressions;

use super::cage_revolve::refresh_cage;
use super::contour_sections::refresh_sections;
use super::inputs::{
    SurfacingGeometryRef, resolve_curve_ref_before, resolve_surface_body_ref_before,
};
use super::network::{
    refresh_network, refresh_planar_loops, refresh_rail_curves, refresh_ruled_profile,
    refresh_skin_sections,
};
use super::object_copy::refresh_instance;
use super::parameter_links::apply_parameter_links;
use super::resolve_curves::refresh_curve3d;
use super::resolve_mesh_subd::refresh_mesh;
use super::resolve_offset::refresh_offset_source;
use super::resolve_pieces::{
    EditedSurface, refresh_fillet, refresh_symmetry, refresh_symmetry_align, refresh_trim_surface,
    refresh_untrimmed,
};
use super::rolled_edge::refresh_rolled_edge;
use super::surface_curve::refresh_surface_curve;
use super::{CurveEditRecipe, SurfacingFeatureDefinition, SurfacingInputRefs, SurfacingOperation};
use crate::feature::non_parametric_base::BrepBodyModel;
use crate::feature::{
    FeatureId, FeatureReadFootprint, FeatureReadKey, work_axis::WorkAxisReference,
};
use crate::history::DocumentSnapshot;
use crate::surfacing::curve_tools::reverse_curve;
use crate::surfacing::curves::NurbsCurve3D;
use crate::surfacing::curves_math::endpoints_prefer_reversed;
use crate::surfacing::primary_surfaces::NurbsSurfacePatch;
use crate::tolerances::{CONFUSION_TOL, SPATIAL_CLOSURE_TOL_CM};
use crate::vec3;
use std::cell::RefCell;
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
    /// ```ignore
    pub fn reads(&self) -> FeatureReadFootprint {
        let refs = &self.recipe.input_refs;
        let mut keys = BTreeSet::new();
        let geometry = [&refs.sketch_curve_refs, &refs.body_refs, &refs.face_refs];
        for r in geometry.into_iter().flatten() {
            keys.extend(r.bound_feature_id().map(FeatureReadKey::Feature));
            keys.extend(r.bound_sketch_id().map(|s| FeatureReadKey::Sketch(s.0)));
        }
        keys.extend(self.picked_axis().map(FeatureReadKey::Feature));
        keys.extend(
            refs.parameter_ids
                .iter()
                .chain(refs.parameter_links.values())
                .copied()
                .map(FeatureReadKey::Parameter),
        );
        FeatureReadFootprint::new(keys, false)
    }

    /// The work axis that gives the direction of a projection.
    fn picked_axis(&self) -> Option<FeatureId> {
        match self.curve_projection()?.picked? {
            WorkAxisReference::Feature(axis) => Some(axis),
            _ => None,
        }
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
    /// ```ignore
    pub fn with_bound_ids(self, snapshot: &DocumentSnapshot) -> Self {
        self.with_change(|recipe| {
            recipe.input_refs.bind_ids(snapshot);
            if let Some(opts) = recipe.boundary_options.as_mut() {
                opts.bind_ids(snapshot);
            }
        })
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
    /// ```ignore
    pub fn in_place_target_feature_id(&self) -> Option<FeatureId> {
        self.replaced_source()
            .and_then(SurfacingGeometryRef::bound_feature_id)
    }

    /// The reference to the body that the first body of this feature replaces.
    pub(crate) fn replaced_source(&self) -> Option<&SurfacingGeometryRef> {
        let is_edit = self.divides_or_joins() || self.operation().is_in_place_edit();
        if self.recipe.keeps_source || !is_edit {
            return None;
        }
        self.in_place_target_ref()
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
    /// ```ignore
    pub fn in_place_target_feature_name(&self) -> Option<&str> {
        self.replaced_source()
            .and_then(SurfacingGeometryRef::body_feature_name)
    }

    fn in_place_target_ref(&self) -> Option<&SurfacingGeometryRef> {
        let refs = self.input_refs();
        let is_target = |r: &&SurfacingGeometryRef| {
            matches!(
                r,
                SurfacingGeometryRef::SurfaceBody { .. } | SurfacingGeometryRef::ModelEdge { .. }
            )
        };
        let body_faces = refs.body_refs.iter().chain(&refs.face_refs);
        if matches!(self.operation(), SurfacingOperation::AlignSurface { .. }) {
            return body_faces.filter(is_target).nth(1);
        }
        body_faces.chain(&refs.sketch_curve_refs).find(is_target)
    }

    /// A curve with its own points is made from them again also when it has no snaps.
    fn has_curve_points(&self) -> bool {
        matches!(
            self.recipe.curve_edit_recipe,
            Some(CurveEditRecipe::Snapped { .. })
        )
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
    /// ```ignore
    pub fn resolve_with_snapshot<S: crate::eval_source::PartEvalSource + ?Sized>(
        &self,
        snapshot: &S,
        self_id: Option<FeatureId>,
    ) -> Result<SurfacingOperation, String> {
        let part = snapshot.to_part_eval_snapshot();
        self.resolve_with_trims(&part, self_id).map(|(op, _)| op)
    }

    /// The stored operation with its inputs and parameters read again.
    pub(super) fn refreshed_operation(
        &self,
        part: &DocumentSnapshot,
        self_id: Option<FeatureId>,
    ) -> Result<EditedSurface, String> {
        let mut op = self.recipe.operation.clone();
        let mut trims = None;
        let refs = &self.recipe.input_refs;
        if refs.has_geometry() || self.has_curve_points() {
            let curve_edit_recipe = self.recipe.curve_edit_recipe.as_ref();
            let ctx = ResolveCtx::new(refs, part, self_id, curve_edit_recipe);
            refresh_geometry_inputs(&mut op, &ctx)?;
            refresh_symmetry(&mut op, &ctx)?;
            trims = ctx.trims.take().filter(|_| op.is_in_place_edit());
        }
        refresh_sizes(&mut op, refs, part)?;
        refresh_curves_on_surfaces(&mut op, refs, part, self_id)?;
        Ok((op, trims))
    }
}

/// The sizes give the places of the section planes, thus this comes after `refresh_sizes`.
fn refresh_curves_on_surfaces(
    op: &mut SurfacingOperation,
    refs: &SurfacingInputRefs,
    part: &DocumentSnapshot,
    self_id: Option<FeatureId>,
) -> Result<(), String> {
    refresh_sections(op, refs, part, self_id)?;
    refresh_surface_curve(op, refs, part, self_id)
}

fn refresh_sizes(
    op: &mut SurfacingOperation,
    refs: &SurfacingInputRefs,
    part: &DocumentSnapshot,
) -> Result<(), String> {
    apply_parameter_expressions(op, &refs.parameter_expressions, &part.parameters)?;
    apply_parameter_links(op, &refs.parameter_links, &part.parameters)
}

pub(super) struct ResolveCtx<'a> {
    pub(super) refs: &'a SurfacingInputRefs,
    pub(super) snapshot: &'a DocumentSnapshot,
    pub(super) self_id: Option<FeatureId>,
    pub(super) curve_edit_recipe: Option<&'a CurveEditRecipe>,
    /// The parts of the surface that the feature changes.
    pub(super) trims: RefCell<Option<BrepBodyModel>>,
}

impl<'a> ResolveCtx<'a> {
    fn new(
        refs: &'a SurfacingInputRefs,
        snapshot: &'a DocumentSnapshot,
        self_id: Option<FeatureId>,
        curve_edit_recipe: Option<&'a CurveEditRecipe>,
    ) -> Self {
        Self {
            refs,
            snapshot,
            self_id,
            curve_edit_recipe,
            trims: RefCell::default(),
        }
    }

    pub(super) fn first_surf_ref(&self) -> Option<&'a SurfacingGeometryRef> {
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

    pub(super) fn work_plane_ref(&self) -> Option<&'a SurfacingGeometryRef> {
        self.refs
            .face_refs
            .iter()
            .chain(&self.refs.body_refs)
            .chain(&self.refs.sketch_curve_refs)
            .find(|r| matches!(r, SurfacingGeometryRef::WorkPlane { .. }))
    }

    pub(super) fn resolve_curves(&self) -> Result<Vec<NurbsCurve3D>, String> {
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

    pub(super) fn first_curve(&self) -> Result<Option<NurbsCurve3D>, String> {
        Ok(self.resolve_curves()?.into_iter().next())
    }

    pub(super) fn resolve_surface_pair(
        &self,
        a: &mut NurbsSurfacePatch,
        b: &mut NurbsSurfacePatch,
    ) -> Result<(), String> {
        let (ra, rb) = self.two_surf_refs();
        if let Some(r) = ra {
            *a = resolve_surface_body_ref_before(self.snapshot, r, self.self_id)?.0;
        }
        if let Some(r) = rb {
            *b = self.edited_surface(r)?;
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
    if refresh_offset_source(op, ctx)? || refresh_surface_op_inputs(op, ctx)? {
        return Ok(());
    }
    refresh_trim_or_curve_inputs(op, ctx)
}

fn refresh_primary_inputs(
    op: &mut SurfacingOperation,
    ctx: &ResolveCtx<'_>,
) -> Result<bool, String> {
    use SurfacingOperation as Op;
    match op {
        Op::Skin { sections, .. } => refresh_skin_sections(sections, ctx)?,
        Op::Network {
            u_curves, v_curves, ..
        } => refresh_network(u_curves, v_curves, ctx)?,
        Op::Rail { .. } => refresh_rail_or_ruled(op, ctx)?,
        Op::Square { c0, c1, d0, d1, .. } => refresh_square_curves(c0, c1, d0, d1, ctx)?,
        Op::Revolve { profile, .. } => refresh_single_curve(profile, ctx)?,
        Op::SetPlanar { .. } => refresh_planar_loops(op, ctx)?,
        _ => return Ok(false),
    }
    Ok(true)
}

fn refresh_rail_or_ruled(op: &mut SurfacingOperation, ctx: &ResolveCtx<'_>) -> Result<(), String> {
    let SurfacingOperation::Rail {
        profile,
        more_profiles,
        rail_1,
        rail_2,
        parallel,
        ..
    } = op
    else {
        return Ok(());
    };
    match rail_2 {
        None if *parallel => refresh_ruled_profile(profile, rail_1, ctx),
        _ => refresh_rail_curves((profile, more_profiles), (rail_1, rail_2), ctx),
    }
}

fn refresh_square_curves(
    c0: &mut NurbsCurve3D,
    c1: &mut NurbsCurve3D,
    d0: &mut NurbsCurve3D,
    d1: &mut NurbsCurve3D,
    ctx: &ResolveCtx<'_>,
) -> Result<(), String> {
    let resolved = ctx.resolve_curves()?;
    if resolved.len() >= 4 {
        let quad = [&resolved[0], &resolved[1], &resolved[2], &resolved[3]];
        (*c0, *c1, *d0, *d1) = orient_square_quad_curves(quad);
        return Ok(());
    }
    for (dst, src) in [c0, c1, d0, d1].into_iter().zip(resolved.iter()) {
        *dst = src.clone();
    }
    Ok(())
}

pub(crate) fn orient_square_quad_curves(
    [r0, r1, r2, r3]: [&NurbsCurve3D; 4],
) -> (NurbsCurve3D, NurbsCurve3D, NurbsCurve3D, NurbsCurve3D) {
    let [c0, c1, d0, d1] = [r0, r1, r2, r3].map(NurbsCurve3D::normalized_domain);
    let Some((fc0, fd0)) = best_shared_corner(&c0, &d0) else {
        return (r0.clone(), r1.clone(), r2.clone(), r3.clone());
    };
    let (c0, d0) = (maybe_reverse(c0, fc0), maybe_reverse(d0, fd0));
    let end = c0.eval(1.0);
    let fd1 = vec3::dist(d1.eval(1.0), end) + CONFUSION_TOL < vec3::dist(d1.eval(0.0), end);
    let d1 = maybe_reverse(d1, fd1);
    let fc1 = endpoints_prefer_reversed((d0.eval(1.0), d1.eval(1.0)), (c1.eval(0.0), c1.eval(1.0)));
    (c0, maybe_reverse(c1, fc1), d0, d1)
}

fn maybe_reverse(curve: NurbsCurve3D, flip: bool) -> NurbsCurve3D {
    if flip { reverse_curve(&curve) } else { curve }
}

fn best_shared_corner(c0: &NurbsCurve3D, d0: &NurbsCurve3D) -> Option<(bool, bool)> {
    let (a0, a1) = (c0.eval(0.0), c0.eval(1.0));
    let (b0, b1) = (d0.eval(0.0), d0.eval(1.0));
    let pairs = [
        ((false, false), vec3::dist(a0, b0)),
        ((false, true), vec3::dist(a0, b1)),
        ((true, false), vec3::dist(a1, b0)),
        ((true, true), vec3::dist(a1, b1)),
    ];
    let (flips, dist) = pairs.into_iter().min_by(|x, y| x.1.total_cmp(&y.1))?;
    (dist <= SPATIAL_CLOSURE_TOL_CM).then_some(flips)
}

pub(super) fn refresh_single_curve(
    target: &mut NurbsCurve3D,
    ctx: &ResolveCtx<'_>,
) -> Result<(), String> {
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
        SurfacingOperation::ExtendSurface { base_surface, .. }
        | SurfacingOperation::RebuildSurface { base_surface, .. }
        | SurfacingOperation::FairSurface { base_surface, .. }
        | SurfacingOperation::ReverseUv { base_surface, .. }
        | SurfacingOperation::DeformSurface { base_surface, .. }
        | SurfacingOperation::CvSculpt { base_surface, .. } => {
            refresh_single_surface(base_surface, ctx)?;
        }
        SurfacingOperation::Flange { spec } => refresh_single_surface(&mut spec.base_surface, ctx)?,
        SurfacingOperation::PlacedCopy { body, .. }
        | SurfacingOperation::ScaledObject { body, .. } => refresh_instance(body, ctx)?,
        _ => return refresh_surface_pair_op_inputs(op, ctx),
    }
    Ok(true)
}

fn refresh_surface_pair_op_inputs(
    op: &mut SurfacingOperation,
    ctx: &ResolveCtx<'_>,
) -> Result<bool, String> {
    match op {
        SurfacingOperation::SurfaceFillet { spec } => refresh_fillet(spec, ctx)?,
        SurfacingOperation::RolledEdge { spec } => refresh_rolled_edge(spec, ctx)?,
        SurfacingOperation::FreeformBlend { spec } => {
            ctx.resolve_surface_pair(&mut spec.surface_a, &mut spec.surface_b)?;
        }
        SurfacingOperation::AlignSurface {
            master_surface,
            slave_surface,
            ..
        } => ctx.resolve_surface_pair(master_surface, slave_surface)?,
        _ => return refresh_symmetry_align(op, ctx),
    }
    Ok(true)
}

pub(super) fn refresh_single_surface(
    target: &mut NurbsSurfacePatch,
    ctx: &ResolveCtx<'_>,
) -> Result<(), String> {
    let Some(r) = ctx.first_surf_ref() else {
        return Ok(());
    };
    *target = ctx.edited_surface(r)?;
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
        SurfacingOperation::UntrimSurface {
            body, face_index, ..
        } => refresh_untrimmed(body, face_index, ctx),
        SurfacingOperation::MeshSurface { mesh, inputs, .. } => refresh_mesh((mesh, inputs), ctx),
        _ => refresh_cage(op, ctx),
    }
}

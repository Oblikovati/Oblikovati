// SPDX-License-Identifier: GPL-2.0-only
//! Dependency footprint (`reads()`), ID binding, and deterministic snapshot re-resolution
//! (including parametric expression evaluation) for `SurfacingFeatureDefinition`
//! (#4248, #4249, #4251, #4252, #4253, #4261).

use super::inputs::{
    SurfacingGeometryRef, resolve_curve_ref_before, resolve_surface_body_ref_before,
    resolve_work_plane_ref,
};
use super::{SurfaceTrimTool, SurfacingCurveKind, SurfacingFeatureDefinition, SurfacingOperation};
use crate::feature::{FeatureId, FeatureReadFootprint, FeatureReadKey};
use crate::history::DocumentSnapshot;
use crate::parameter::ParameterCollection;
use crate::quantity::{Dimension, Quantity};
use crate::surfacing::curves::NurbsCurve3D;
use crate::surfacing::primary_surfaces::{SkinCrownMode, SkinOptions};
use crate::surfacing::trim_extend::surface_plane_section_curve;
use std::collections::{BTreeMap, BTreeSet};

impl SurfacingFeatureDefinition {
    /// Upstream dependency footprint read by this surfacing feature (features, sketches, parameters).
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
    pub fn with_bound_ids(self, snapshot: &DocumentSnapshot) -> Self {
        let mut recipe = (*self.recipe).clone();
        recipe.input_refs.bind_ids(snapshot);
        Self {
            recipe: std::sync::Arc::new(recipe),
        }
    }

    /// Return the referenced upstream feature `FeatureId` whose body this feature supersedes
    /// in place, or `None` when not an in-place edit or when no ID is bound yet.
    pub fn in_place_target_feature_id(&self) -> Option<FeatureId> {
        if !self.operation().is_in_place_edit() {
            return None;
        }
        self.in_place_target_ref()
            .and_then(SurfacingGeometryRef::bound_feature_id)
    }

    /// Return the referenced upstream feature name whose body this feature replaces in place,
    /// or `None` for creation operations and unreferenced standalone operations.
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
    pub fn resolve_with_snapshot<S: crate::eval_source::PartEvalSource + ?Sized>(
        &self,
        snapshot: &S,
        self_id: Option<FeatureId>,
    ) -> Result<SurfacingOperation, String> {
        let part = snapshot.to_part_eval_snapshot();
        let snapshot = &part;
        let mut op = self.recipe.operation.clone();
        let refs = &self.recipe.input_refs;
        if !refs.sketch_curve_refs.is_empty()
            || !refs.body_refs.is_empty()
            || !refs.face_refs.is_empty()
        {
            refresh_geometry_inputs(&mut op, refs, snapshot, self_id)?;
        }
        if !refs.parameter_expressions.is_empty() {
            apply_parameter_expressions(
                &mut op,
                &refs.parameter_expressions,
                &snapshot.parameters,
            )?;
        }
        Ok(op)
    }
}

fn refresh_geometry_inputs(
    op: &mut SurfacingOperation,
    refs: &super::SurfacingInputRefs,
    snapshot: &DocumentSnapshot,
    self_id: Option<FeatureId>,
) -> Result<(), String> {
    let first_surf_ref = || refs.body_refs.first().or_else(|| refs.face_refs.first());
    let two_surf_refs = || {
        let mut iter = refs
            .body_refs
            .iter()
            .chain(&refs.face_refs)
            .filter(|r| matches!(r, SurfacingGeometryRef::SurfaceBody { .. }));
        (iter.next(), iter.next())
    };
    let resolve_curves = |list: &[SurfacingGeometryRef]| -> Result<Vec<NurbsCurve3D>, String> {
        list.iter()
            .filter(|r| {
                matches!(
                    r,
                    SurfacingGeometryRef::SketchCurve { .. }
                        | SurfacingGeometryRef::ModelEdge { .. }
                )
            })
            .map(|r| resolve_curve_ref_before(snapshot, r, self_id))
            .collect()
    };

    match op {
        SurfacingOperation::Skin { sections, .. } => {
            let resolved = resolve_curves(&refs.sketch_curve_refs)?;
            if !resolved.is_empty() {
                *sections = resolved;
            }
        }
        SurfacingOperation::Rail {
            profile,
            rail_1,
            rail_2,
            ..
        } => {
            let resolved = resolve_curves(&refs.sketch_curve_refs)?;
            if let Some(c) = resolved.first() {
                *profile = c.clone();
            }
            if let Some(c) = resolved.get(1) {
                *rail_1 = c.clone();
            }
            if let Some(c) = resolved.get(2) {
                *rail_2 = Some(c.clone());
            }
        }
        SurfacingOperation::Square { c0, c1, d0, d1, .. } => {
            let resolved = resolve_curves(&refs.sketch_curve_refs)?;
            if let Some(c) = resolved.first() {
                *c0 = c.clone();
            }
            if let Some(c) = resolved.get(1) {
                *c1 = c.clone();
            }
            if let Some(c) = resolved.get(2) {
                *d0 = c.clone();
            }
            if let Some(c) = resolved.get(3) {
                *d1 = c.clone();
            }
        }
        SurfacingOperation::Revolve { profile, .. } => {
            if let Some(c) = resolve_curves(&refs.sketch_curve_refs)?.into_iter().next() {
                *profile = c;
            }
        }
        SurfacingOperation::SetPlanar { boundary, .. } => {
            if let Some(c) = resolve_curves(&refs.sketch_curve_refs)?.into_iter().next() {
                *boundary = c;
            }
        }
        SurfacingOperation::SurfaceOffset { base_surface, .. }
        | SurfacingOperation::ExtendSurface { base_surface, .. }
        | SurfacingOperation::RebuildSurface { base_surface, .. }
        | SurfacingOperation::FairSurface { base_surface, .. }
        | SurfacingOperation::DeformSurface { base_surface, .. }
        | SurfacingOperation::CvSculpt { base_surface, .. } => {
            if let Some(r) = first_surf_ref() {
                let (patch, _) = resolve_surface_body_ref_before(snapshot, r, self_id)?;
                *base_surface = patch;
            }
        }
        SurfacingOperation::Flange { spec } => {
            if let Some(r) = first_surf_ref() {
                let (patch, _) = resolve_surface_body_ref_before(snapshot, r, self_id)?;
                spec.base_surface = patch;
            }
        }
        SurfacingOperation::SurfaceFillet { spec } => {
            let (ra, rb) = two_surf_refs();
            if let Some(r) = ra {
                spec.surface_a = resolve_surface_body_ref_before(snapshot, r, self_id)?.0;
            }
            if let Some(r) = rb {
                spec.surface_b = resolve_surface_body_ref_before(snapshot, r, self_id)?.0;
            }
        }
        SurfacingOperation::FreeformBlend { spec } => {
            let (ra, rb) = two_surf_refs();
            if let Some(r) = ra {
                spec.surface_a = resolve_surface_body_ref_before(snapshot, r, self_id)?.0;
            }
            if let Some(r) = rb {
                spec.surface_b = resolve_surface_body_ref_before(snapshot, r, self_id)?.0;
            }
        }
        SurfacingOperation::AlignSurface {
            master_surface,
            slave_surface,
            ..
        } => {
            let (ra, rb) = two_surf_refs();
            if let Some(r) = ra {
                *master_surface = resolve_surface_body_ref_before(snapshot, r, self_id)?.0;
            }
            if let Some(r) = rb {
                *slave_surface = resolve_surface_body_ref_before(snapshot, r, self_id)?.0;
            }
        }
        SurfacingOperation::TrimSurface {
            base_surface,
            base_body,
            tool,
            ..
        } => {
            if let Some(r) = first_surf_ref() {
                let (patch, prior_body) = resolve_surface_body_ref_before(snapshot, r, self_id)?;
                *base_surface = patch;
                *base_body = prior_body.map(Box::new);
            }
            match tool {
                SurfaceTrimTool::Curve3D { curve, .. } => {
                    if let Some(c) = resolve_curves(&refs.sketch_curve_refs)?.into_iter().next() {
                        *curve = c;
                    }
                }
                SurfaceTrimTool::Plane { origin, normal } => {
                    if let Some(wp) = refs
                        .face_refs
                        .iter()
                        .chain(&refs.body_refs)
                        .chain(&refs.sketch_curve_refs)
                        .find(|r| matches!(r, SurfacingGeometryRef::WorkPlane { .. }))
                    {
                        let (o, n) = resolve_work_plane_ref(snapshot, wp)?;
                        *origin = o;
                        *normal = n;
                    }
                }
                SurfaceTrimTool::UvLoop { .. } => {}
            }
        }
        SurfacingOperation::Curve3D { kind, curve } => {
            if *kind == SurfacingCurveKind::SectionCurve {
                if let Some(surf_ref) = first_surf_ref()
                    && let Some(wp_ref) = refs
                        .face_refs
                        .iter()
                        .chain(&refs.body_refs)
                        .chain(&refs.sketch_curve_refs)
                        .find(|r| matches!(r, SurfacingGeometryRef::WorkPlane { .. }))
                {
                    let (patch, _) = resolve_surface_body_ref_before(snapshot, surf_ref, self_id)?;
                    let (origin, normal) = resolve_work_plane_ref(snapshot, wp_ref)?;
                    *curve = surface_plane_section_curve(
                        &patch,
                        origin,
                        normal,
                        curve.degree.max(1),
                        25,
                    )
                    .map_err(|e| e.to_string())?;
                }
            } else if let Some(c) = resolve_curves(&refs.sketch_curve_refs)?.into_iter().next() {
                *curve = c;
            }
        }
        _ => {}
    }
    Ok(())
}

/// Evaluate `parameter_expressions` against `parameters` and apply each scalar onto `op`.
pub fn apply_parameter_expressions(
    op: &mut SurfacingOperation,
    expressions: &BTreeMap<String, String>,
    parameters: &ParameterCollection<u64>,
) -> Result<(), String> {
    let scale = parameters.units().working_scale();
    for (key, expr) in expressions {
        let qty = parameters
            .evaluate_expression(expr)
            .map_err(|e| format!("surfacing parameter expression {key:?} = {expr:?}: {e}"))?;
        apply_single_parameter(op, key.trim(), qty, scale)?;
    }
    Ok(())
}

fn quantity_to_cm(qty: Quantity, working_scale: f64) -> f64 {
    match qty.dimension {
        Dimension::Length => qty.value * working_scale,
        _ => qty.value,
    }
}

fn quantity_to_rad(qty: Quantity) -> f64 {
    qty.value
}

fn quantity_to_deg(qty: Quantity) -> f64 {
    match qty.dimension {
        Dimension::Angle => qty.value.to_degrees(),
        _ => qty.value,
    }
}

fn apply_single_parameter(
    op: &mut SurfacingOperation,
    key: &str,
    qty: Quantity,
    scale: f64,
) -> Result<(), String> {
    let cm = quantity_to_cm(qty, scale);
    match (op, key) {
        (SurfacingOperation::Skin { options, .. }, "crown") => {
            let opts = options.get_or_insert_with(SkinOptions::default);
            opts.crown = match (opts.crown, qty.dimension) {
                (_, Dimension::Length) => SkinCrownMode::Absolute(cm),
                (SkinCrownMode::Absolute(_), _) => SkinCrownMode::Absolute(cm),
                _ => SkinCrownMode::Proportional(qty.value),
            };
        }
        (SurfacingOperation::Rail { crown, .. }, "crown")
        | (SurfacingOperation::Square { crown, .. }, "crown") => *crown = cm,
        (SurfacingOperation::FreeformBlend { spec }, "crown") => spec.crown = cm,
        (SurfacingOperation::FreeformBlend { spec }, "scaleA") => spec.scale_a = qty.value,
        (SurfacingOperation::FreeformBlend { spec }, "scaleB") => spec.scale_b = qty.value,
        (SurfacingOperation::Flange { spec }, "crown") => spec.crown = cm,
        (SurfacingOperation::Flange { spec }, "length" | "height") => spec.length = cm,
        (SurfacingOperation::Flange { spec }, "angle" | "draftAngleDeg" | "draftAngle") => {
            spec.draft_angle_deg = quantity_to_deg(qty);
        }
        (SurfacingOperation::SurfaceFillet { spec }, "radius") => spec.radius = cm,
        (SurfacingOperation::SurfaceFillet { spec }, "formFactor") => spec.form_factor = qty.value,
        (SurfacingOperation::SurfaceOffset { distance, .. }, "distance") => *distance = cm,
        (
            SurfacingOperation::ExtendSurface {
                distance, percent, ..
            },
            "distance",
        ) => {
            *distance = Some(cm);
            *percent = None;
        }
        (
            SurfacingOperation::ExtendSurface {
                distance, percent, ..
            },
            "percent",
        ) => {
            *percent = Some(qty.value);
            *distance = None;
        }
        (SurfacingOperation::Revolve { angle_rad, .. }, "angle" | "angleRad") => {
            *angle_rad = quantity_to_rad(qty);
        }
        (SurfacingOperation::PrimitivePlane { width, .. }, "width") => *width = cm,
        (SurfacingOperation::PrimitivePlane { height, .. }, "height") => *height = cm,
        (SurfacingOperation::PrimitiveCylinder { radius, .. }, "radius") => *radius = cm,
        (SurfacingOperation::PrimitiveCylinder { height, .. }, "height") => *height = cm,
        (SurfacingOperation::PrimitiveSphere { radius, .. }, "radius") => *radius = cm,
        (SurfacingOperation::PrimitiveCone { bottom_radius, .. }, "bottomRadius") => {
            *bottom_radius = cm;
        }
        (SurfacingOperation::PrimitiveCone { top_radius, .. }, "topRadius") => *top_radius = cm,
        (SurfacingOperation::PrimitiveCone { height, .. }, "height") => *height = cm,
        (SurfacingOperation::PrimitiveTorus { major_radius, .. }, "majorRadius") => {
            *major_radius = cm;
        }
        (SurfacingOperation::PrimitiveTorus { minor_radius, .. }, "minorRadius") => {
            *minor_radius = cm;
        }
        (SurfacingOperation::PrimitiveCube { size_x, .. }, "sizeX" | "width") => *size_x = cm,
        (SurfacingOperation::PrimitiveCube { size_y, .. }, "sizeY" | "depth") => *size_y = cm,
        (SurfacingOperation::PrimitiveCube { size_z, .. }, "sizeZ" | "height") => *size_z = cm,
        (SurfacingOperation::AlignSurface { gap, .. }, "gap") => *gap = Some(qty.value),
        (
            SurfacingOperation::FairSurface {
                smoothing_factor, ..
            },
            "smoothingFactor",
        ) => {
            *smoothing_factor = qty.value;
        }
        (SurfacingOperation::DeformSurface { magnitude, .. }, "magnitude") => *magnitude = cm,
        _ => {}
    }
    Ok(())
}

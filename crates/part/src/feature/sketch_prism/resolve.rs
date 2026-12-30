// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::{
    feature::{
        FeatureReadFootprint, FeatureReadKey, work_geometry::WorkGeometryEvaluation,
        work_plane::WorkPlaneResolver,
    },
    history::{DocumentSnapshot, ResolvedDocumentSketch},
    sketch::SketchPlane,
};
/// Current immutable inputs borrowed from their owners; never a saved frame or a stored kernel result.
#[derive(Debug)]
pub struct ResolvedSketchPrism<'a> {
    pub sketch: ResolvedDocumentSketch<'a>,
    pub sweep_start: SketchPlane,
    pub selection: &'a SketchPrismSelection,
    pub additional_outputs: &'a [SketchPrismOutput],
    pub displacement: [f64; 3],
    /// The taper on the side that the displacement goes to.
    pub taper_radians: f64,
    /// The taper on the side behind the profile; only a two-sided sweep reads it.
    pub second_taper_radians: f64,
    /// The distance from `sweep_start` to the profile, for a tapered sweep with two sides.
    pub neutral: Option<f64>,
    pub flip_side_to_cut: bool,
    /// The sweep makes the sides of the profile and no caps.
    pub surface: bool,
    pub thin_feature: Option<ResolvedThinFeature>,
    pub end_faces: EndFaceUse,
}
impl<'a> ResolvedSketchPrism<'a> {
    /// The same inputs with one profile and one side; the caller sets the sweep.
    pub(crate) fn one_side(
        &self,
        selection: &'a SketchPrismSelection,
        taper_radians: f64,
    ) -> ResolvedSketchPrism<'a> {
        ResolvedSketchPrism {
            sketch: ResolvedDocumentSketch { ..self.sketch },
            sweep_start: self.sweep_start,
            selection,
            additional_outputs: &[],
            displacement: self.displacement,
            taper_radians,
            second_taper_radians: 0.,
            neutral: None,
            flip_side_to_cut: false,
            surface: self.surface,
            thin_feature: self.thin_feature,
            end_faces: self.end_faces,
        }
    }
}
impl SketchPrismDefinition {
    /// Require current converged geometry, placement, and finite length inputs without side effects.
    ///
    /// # Example
    /// ```ignore
    /// # use oblikovati_part::{eval_source::PartEvalSnapshot, feature::sketch_prism::SketchPrismDefinition};
    /// # fn inspect(def: &SketchPrismDefinition, snap: &PartEvalSnapshot) {
    /// let _resolved = def.resolve(snap);
    /// # }
    /// ```
    pub fn resolve<'a>(
        &'a self,
        snapshot: &'a DocumentSnapshot,
    ) -> Result<ResolvedSketchPrism<'a>, SketchPrismError> {
        let sketch = snapshot
            .require_converged_resolved_sketch(self.sketch)
            .map_err(|cause| self.decline(SketchPrismCause::Placement(cause)))?;
        let datums = self.resolve_unbound_extent_datums(snapshot)?;
        self.resolve_current_sketch(snapshot, sketch, &datums, extent::missing_target_bounds)
    }
    fn resolve_unbound_extent_datums(
        &self,
        snapshot: &DocumentSnapshot,
    ) -> Result<WorkGeometryEvaluation, SketchPrismError> {
        use crate::feature::work_plane::WorkPlaneReference;
        if matches!(
            self.extent,
            Some(SketchPrismExtent::DistanceFromPlane {
                from: WorkPlaneReference::Feature(_)
            })
        ) {
            return snapshot
                .effective_work_geometry()
                .evaluate_work_geometry_with_sketches(&snapshot.parameters, &snapshot.sketches)
                .map_err(|cause| self.decline(SketchPrismCause::Definition(cause.to_string())));
        }
        Ok(WorkGeometryEvaluation::default())
    }
    pub(crate) fn resolve_with_datums<'a>(
        &'a self,
        snapshot: &'a DocumentSnapshot,
        datums: &WorkGeometryEvaluation,
        resolver: &impl WorkPlaneResolver,
        target_span: impl FnMut(SketchPlane, ThroughAllDirection) -> Result<(f64, f64), String>,
    ) -> Result<ResolvedSketchPrism<'a>, SketchPrismError> {
        let sketch = snapshot
            .require_converged_sketch_with_datums(self.sketch, datums)
            .map_err(|cause| self.decline(SketchPrismCause::Placement(cause)))?;
        self.resolve_current_sketch(snapshot, sketch, resolver, target_span)
    }
    pub(crate) fn resolve_for_surface_extent<'a>(
        &'a self,
        snapshot: &'a DocumentSnapshot,
        datums: &WorkGeometryEvaluation,
    ) -> Result<ResolvedSketchPrism<'a>, SketchPrismError> {
        let sketch = snapshot
            .require_converged_sketch_with_datums(self.sketch, datums)
            .map_err(|cause| self.decline(SketchPrismCause::Placement(cause)))?;
        let tapers = self.taper_angles(snapshot)?;
        let thin = self.resolve_thin_feature(snapshot)?;
        let plane = sketch.plane;
        Ok(self.build_resolved_prism((sketch, plane, [0., 0., 1.]), (tapers, None, thin)))
    }

    fn resolve_current_sketch<'a>(
        &'a self,
        snapshot: &'a DocumentSnapshot,
        sketch: ResolvedDocumentSketch<'a>,
        resolver: &impl WorkPlaneResolver,
        target_span: impl FnMut(SketchPlane, ThroughAllDirection) -> Result<(f64, f64), String>,
    ) -> Result<ResolvedSketchPrism<'a>, SketchPrismError> {
        self.require_extended_faces()?;
        let mut disp = self.resolve_displacement(snapshot)?;
        let ([offset, depth], profile) =
            self.resolve_span((snapshot, sketch.plane), resolver, target_span, disp[2])?;
        disp[2] = depth;
        let start = self.sweep_start(sketch.plane, offset)?;
        let tapers = self.swept_tapers(self.taper_angles(snapshot)?);
        let neutral = tapers::neutral_distance(profile, depth, tapers);
        let thin = self.resolve_thin_feature(snapshot)?;
        Ok(self.build_resolved_prism((sketch, start, disp), (tapers, neutral, thin)))
    }

    fn build_resolved_prism<'a>(
        &'a self,
        (sketch, sweep_start, displacement): (ResolvedDocumentSketch<'a>, SketchPlane, [f64; 3]),
        (tapers, neutral, thin_feature): ([f64; 2], Option<f64>, Option<ResolvedThinFeature>),
    ) -> ResolvedSketchPrism<'a> {
        ResolvedSketchPrism {
            sketch,
            sweep_start,
            selection: &self.selection,
            additional_outputs: &self.additional_outputs,
            displacement,
            taper_radians: tapers[0],
            second_taper_radians: tapers[1],
            neutral,
            flip_side_to_cut: self.flip_side_to_cut,
            surface: self.surface,
            thin_feature,
            end_faces: self.end_faces,
        }
    }
    fn resolve_thin_feature(
        &self,
        snapshot: &DocumentSnapshot,
    ) -> Result<Option<ResolvedThinFeature>, SketchPrismError> {
        self.thin_feature
            .map(|spec| spec.resolve(&snapshot.parameters))
            .transpose()
            .map_err(|cause| self.decline(SketchPrismCause::Definition(cause)))
    }
    /// The start and the length of the sweep from the sketch plane, and the distance from that start
    /// to the plane of the profile.
    fn resolve_span(
        &self,
        (snapshot, plane): (&DocumentSnapshot, SketchPlane),
        resolver: &impl WorkPlaneResolver,
        mut target: impl FnMut(SketchPlane, ThroughAllDirection) -> Result<(f64, f64), String>,
        depth: f64,
    ) -> Result<([f64; 2], f64), SketchPrismError> {
        let start = match &self.extent {
            Some(SketchPrismExtent::DistanceFromPlane { from }) => {
                extent::plane_offset(plane, from, resolver).map_err(|c| self.decline(c))?
            }
            Some(ext) => {
                let (o, s) =
                    self.resolve_bounded_extent((snapshot, plane), resolver, &mut target, ext)?;
                return Ok(([o, s], -o));
            }
            None => 0.,
        };
        self.resolve_normal_span(snapshot, start, depth)
    }

    fn resolve_normal_span(
        &self,
        snapshot: &DocumentSnapshot,
        start: f64,
        depth: f64,
    ) -> Result<([f64; 2], f64), SketchPrismError> {
        self.validate_normal_source(depth)
            .map_err(|c| self.decline(c))?;
        let (offset, span) = self.normal_span(snapshot, depth)?;
        Ok(([start + offset, span], -offset))
    }

    /// A distance has no border. The caller then cuts the extrusion with the face itself.
    fn require_extended_faces(&self) -> Result<(), SketchPrismError> {
        if !self.end_faces.own_border {
            return Ok(());
        }
        let message = "extrude without Extend Face: expected the shape of the face";
        Err(self.decline(SketchPrismCause::Definition(message.into())))
    }

    fn resolve_bounded_extent(
        &self,
        (snapshot, plane): (&DocumentSnapshot, SketchPlane),
        resolver: &impl WorkPlaneResolver,
        target: &mut dyn FnMut(SketchPlane, ThroughAllDirection) -> Result<(f64, f64), String>,
        extent: &SketchPrismExtent,
    ) -> Result<(f64, f64), SketchPrismError> {
        match extent {
            SketchPrismExtent::Directional { first, second } => self
                .resolve_directional_planar_span(
                    (snapshot, plane),
                    resolver,
                    target,
                    (first, second.as_ref()),
                ),
            other => other
                .span(plane, resolver, target)
                .map_err(|c| self.decline(c)),
        }
    }

    fn resolve_directional_planar_span(
        &self,
        (snapshot, plane): (&DocumentSnapshot, SketchPlane),
        resolver: &impl WorkPlaneResolver,
        target: &mut dyn FnMut(SketchPlane, ThroughAllDirection) -> Result<(f64, f64), String>,
        (first, second): (&ExtrudeEndCondition, Option<&ExtrudeEndCondition>),
    ) -> Result<(f64, f64), SketchPrismError> {
        let sign1 = if self.direction == SketchPrismDirection::Negative {
            -1.0
        } else {
            1.0
        };
        let z1 = self.resolve_end_offset(first, plane, sign1, snapshot, resolver, target)?;
        let z2 = match second {
            Some(c) => self.resolve_end_offset(c, plane, -sign1, snapshot, resolver, target)?,
            None => 0.0,
        };
        self.finalize_directional_span(z1, z2, second.is_none())
    }

    fn resolve_end_offset(
        &self,
        cond: &ExtrudeEndCondition,
        plane: SketchPlane,
        sign: f64,
        snapshot: &DocumentSnapshot,
        resolver: &impl WorkPlaneResolver,
        target: &mut dyn FnMut(SketchPlane, ThroughAllDirection) -> Result<(f64, f64), String>,
    ) -> Result<f64, SketchPrismError> {
        cond.try_resolve_planar_offset(plane, sign, &snapshot.parameters, resolver, target)
            .map_err(|cause| self.decline(cause))?
            .ok_or_else(|| {
                self.decline(SketchPrismCause::Definition(
                    "directional extent requires surface trimming".into(),
                ))
            })
    }

    fn finalize_directional_span(
        &self,
        z1: f64,
        z2: f64,
        single_direction: bool,
    ) -> Result<(f64, f64), SketchPrismError> {
        let tol = crate::tolerances::SINGULARITY_TOL;
        if single_direction && self.taper.is_some() {
            return self.check_directional_bound(
                z1.is_finite() && z1.abs() >= tol,
                (0.0, z1),
                || format!("directional extent offset {z1:?}: expected nonzero finite bound"),
            );
        }
        let (lo, hi) = (z1.min(z2), z1.max(z2));
        let span = hi - lo;
        self.check_directional_bound(span.is_finite() && span > tol, (lo, span), || {
            format!("directional extent offsets {z1:?} and {z2:?}: expected distinct finite bounds")
        })
    }

    fn check_directional_bound(
        &self,
        ok: bool,
        value: (f64, f64),
        msg: impl FnOnce() -> String,
    ) -> Result<(f64, f64), SketchPrismError> {
        ok.then_some(value)
            .ok_or_else(|| self.decline(SketchPrismCause::Definition(msg())))
    }
    fn normal_span(
        &self,
        snapshot: &DocumentSnapshot,
        depth: f64,
    ) -> Result<(f64, f64), SketchPrismError> {
        if let Some(source) = self.second_depth {
            return self.two_sided_span(snapshot, source, depth);
        }
        Ok(match self.direction {
            SketchPrismDirection::Negative => (0., -depth),
            SketchPrismDirection::Symmetric => (-depth / 2., depth),
            _ => (0., depth),
        })
    }

    fn two_sided_span(
        &self,
        snapshot: &DocumentSnapshot,
        source: DatumLength,
        depth: f64,
    ) -> Result<(f64, f64), SketchPrismError> {
        let second = self.resolve_second_depth(snapshot, source)?;
        let span = depth + second;
        if !span.is_finite() {
            return Err(self.decline(SketchPrismCause::Definition(format!(
                "prism depths {depth:?} and {second:?}: expected a finite total span"
            ))));
        }
        Ok((-second, span))
    }

    fn resolve_second_depth(
        &self,
        snapshot: &DocumentSnapshot,
        source: DatumLength,
    ) -> Result<f64, SketchPrismError> {
        let second = source.resolve(&snapshot.parameters).map_err(|cause| {
            self.decline(SketchPrismCause::Length {
                axis: 3,
                source,
                cause,
            })
        })?;
        validation::require_second_depth(second).map_err(|cause| self.decline(cause))?;
        Ok(second)
    }
    fn sweep_start(
        &self,
        plane: SketchPlane,
        offset: f64,
    ) -> Result<SketchPlane, SketchPrismError> {
        if offset == 0. {
            return Ok(plane);
        }
        let mut start = plane.recipe();
        let normal = plane.normal();
        start.origin = std::array::from_fn(|axis| normal[axis].mul_add(offset, start.origin[axis]));
        SketchPlane::from_recipe(start, plane.options())
            .map_err(|cause| self.decline(SketchPrismCause::Sketch(cause)))
    }
    pub(super) fn resolve_displacement(
        &self,
        snapshot: &DocumentSnapshot,
    ) -> Result<[f64; 3], SketchPrismError> {
        let mut values = [0.; 3];
        for (axis, source) in self.displacement.into_iter().enumerate() {
            values[axis] = source.resolve(&snapshot.parameters).map_err(|cause| {
                self.decline(SketchPrismCause::Length {
                    axis,
                    source,
                    cause,
                })
            })?;
        }
        Ok(values)
    }
    /// Attribute the sketch, placement, dimensions, and displacement sources in the current document.
    ///
    /// # Example
    /// ```ignore
    /// # use oblikovati_part::{eval_source::PartEvalSnapshot, feature::sketch_prism::SketchPrismDefinition};
    /// # fn footprint(def: &SketchPrismDefinition, snap: &PartEvalSnapshot) {
    /// let _reads = def.reads(snap);
    /// # }
    /// ```
    pub fn reads<S: crate::eval_source::PartEvalSource + ?Sized>(
        &self,
        snapshot: &S,
    ) -> Result<FeatureReadFootprint, SketchPrismError> {
        let part = snapshot.to_part_eval_snapshot();
        if let Some(spatial) = part.sketches.spatial(self.sketch) {
            return Ok(self.spatial_reads(&part, spatial));
        }
        let sketch = part
            .sketches
            .get(self.sketch)
            .map_err(|cause| self.decline(SketchPrismCause::Sketch(cause)))?;
        let reads = sketch.read_footprint();
        let mut keys = reads.keys().clone();
        keys.extend(self.source_reads().keys());
        Ok(FeatureReadFootprint::new(
            keys,
            reads.has_unattributed_reads(),
        ))
    }

    fn spatial_reads(
        &self,
        snapshot: &DocumentSnapshot,
        spatial: &crate::spatial_sketch::SpatialSketch,
    ) -> FeatureReadFootprint {
        let mut keys = self.source_reads().keys().clone();
        let mut unattributed = false;
        for parent_id in spatial.linked_planar_sketches() {
            keys.insert(FeatureReadKey::Sketch(parent_id.0));
            let Ok(parent) = snapshot.sketches.get(parent_id) else {
                continue;
            };
            keys.extend(parent.read_footprint().keys());
            unattributed |= parent.read_footprint().has_unattributed_reads();
        }
        FeatureReadFootprint::new(keys, unattributed)
    }
}

impl SketchPrismDefinition {
    /// Attribute direct authored sources without requiring evaluated geometry.
    ///
    /// # Example
    /// ```ignore
    /// # use oblikovati_part::feature::sketch_prism::SketchPrismDefinition;
    /// # fn inspect(def: &SketchPrismDefinition) {
    /// let _reads = def.source_reads();
    /// # }
    /// ```
    pub fn source_reads(&self) -> FeatureReadFootprint {
        let keys = std::iter::once(FeatureReadKey::Sketch(self.sketch.0))
            .chain(self.parameter_read_keys())
            .chain(self.extent.iter().flat_map(SketchPrismExtent::reads))
            .chain(
                self.all_boolean_targets()
                    .map(|target| FeatureReadKey::Feature(target.source())),
            );
        FeatureReadFootprint::new(keys, self.is_auto_boolean())
    }

    fn parameter_read_keys(&self) -> impl Iterator<Item = FeatureReadKey> + '_ {
        self.displacement
            .into_iter()
            .chain(self.second_depth)
            .chain(self.thin_feature.map(|spec| spec.thickness))
            .chain(self.thin_feature.and_then(|spec| spec.thickness2))
            .filter_map(DatumLength::parameter)
            .chain(self.taper.and_then(DatumAngle::parameter_id))
            .chain(self.second_taper.and_then(DatumAngle::parameter_id))
            .map(FeatureReadKey::Parameter)
    }
}

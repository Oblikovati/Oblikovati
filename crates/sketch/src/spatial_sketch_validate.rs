// SPDX-License-Identifier: GPL-2.0-only
//! Geometry validation helpers for `SpatialSketch`.
use std::collections::BTreeSet;

use super::{
    SpatialSketch, SpatialSketchArc, SpatialSketchAxisConstraint, SpatialSketchColinearConstraint,
    SpatialSketchEqualConstraint, SpatialSketchFixConstraint, SpatialSketchHelix,
    SpatialSketchLine, SpatialSketchParallelConstraint, SpatialSketchPerpendicularConstraint,
    SpatialSketchPoint, constraints, edit_helpers::SpatialSketchCoreInput, equal, parallel,
    perpendicular, tangent,
};
use crate::sketch::SketchEntityId;

struct CoreEntitySets {
    points: BTreeSet<SketchEntityId>,
    lines: BTreeSet<SketchEntityId>,
    arcs: BTreeSet<SketchEntityId>,
    splines: BTreeSet<SketchEntityId>,
}

pub(super) fn validate_core_geometry(core: &SpatialSketchCoreInput) -> Result<(), String> {
    let mut identities = BTreeSet::new();
    let points = validate_points_and_centers(&core.points, &core.center_points, &mut identities)?;
    let sets = validate_core_curves(core, points, &mut identities)?;
    validate_core_constraints(core, &sets, &mut identities)?;
    validate_relational_constraints(&core.extra_constraints, &sets, &mut identities)
}

fn validate_points_and_centers(
    points: &[SpatialSketchPoint],
    center_points: &[SketchEntityId],
    identities: &mut BTreeSet<SketchEntityId>,
) -> Result<BTreeSet<SketchEntityId>, String> {
    for point in points {
        validate_point_position(point, identities)?;
    }
    let point_ids = identities.clone();
    for &cp in center_points {
        if !point_ids.contains(&cp) {
            return Err(format!(
                "spatial center point {cp:?}: expected a point in the same sketch"
            ));
        }
    }
    Ok(point_ids)
}

fn validate_point_position(
    point: &SpatialSketchPoint,
    identities: &mut BTreeSet<SketchEntityId>,
) -> Result<(), String> {
    validate_identity(identities, point.id)?;
    if !point.position.iter().all(|value| value.is_finite()) {
        return Err(format!(
            "spatial point {:?} position {:?}: expected three finite coordinates",
            point.id, point.position
        ));
    }
    Ok(())
}

fn validate_core_curves(
    core: &SpatialSketchCoreInput,
    points: BTreeSet<SketchEntityId>,
    identities: &mut BTreeSet<SketchEntityId>,
) -> Result<CoreEntitySets, String> {
    let lines = validate_lines(&core.lines, &points, identities)?;
    let arcs = validate_arcs(&core.arcs, &points, identities)?;
    let splines = validate_splines(&core.splines, &points, identities)?;
    validate_helices(&core.helices, identities)?;
    Ok(CoreEntitySets {
        points,
        lines,
        arcs,
        splines,
    })
}

fn validate_lines(
    lines: &[SpatialSketchLine],
    point_ids: &BTreeSet<SketchEntityId>,
    identities: &mut BTreeSet<SketchEntityId>,
) -> Result<BTreeSet<SketchEntityId>, String> {
    let mut ids = BTreeSet::new();
    for line in lines {
        validate_identity(identities, line.id)?;
        validate_line_endpoints(line, point_ids)?;
        ids.insert(line.id);
    }
    Ok(ids)
}

fn validate_arcs(
    arcs: &[SpatialSketchArc],
    point_ids: &BTreeSet<SketchEntityId>,
    identities: &mut BTreeSet<SketchEntityId>,
) -> Result<BTreeSet<SketchEntityId>, String> {
    let mut ids = BTreeSet::new();
    for arc in arcs {
        validate_identity(identities, arc.id)?;
        arc.validate(point_ids)?;
        ids.insert(arc.id);
    }
    Ok(ids)
}

fn validate_splines(
    splines: &[super::SpatialSketchControlVertexSpline],
    point_ids: &BTreeSet<SketchEntityId>,
    identities: &mut BTreeSet<SketchEntityId>,
) -> Result<BTreeSet<SketchEntityId>, String> {
    let mut ids = BTreeSet::new();
    for spline in splines {
        validate_identity(identities, spline.id)?;
        spline.validate(point_ids)?;
        ids.insert(spline.id);
    }
    Ok(ids)
}

fn validate_helices(
    helices: &[SpatialSketchHelix],
    identities: &mut BTreeSet<SketchEntityId>,
) -> Result<(), String> {
    for helix in helices {
        validate_identity(identities, helix.id)?;
        helix.validate()?;
    }
    Ok(())
}

fn validate_core_constraints(
    core: &SpatialSketchCoreInput,
    sets: &CoreEntitySets,
    identities: &mut BTreeSet<SketchEntityId>,
) -> Result<(), String> {
    let extra = &core.extra_constraints;
    constraints::validate_constraints(
        &core.constraints,
        &core.axis_constraints,
        &extra.fix_constraints,
        &extra.colinear_constraints,
        &core.length_annotations,
        &core.radius_annotations,
        &sets.points,
        &sets.lines,
        &sets.arcs,
        identities,
    )
}

fn validate_relational_constraints(
    extra: &super::edit_helpers::SpatialSketchExtraConstraints,
    sets: &CoreEntitySets,
    identities: &mut BTreeSet<SketchEntityId>,
) -> Result<(), String> {
    equal::validate_equal_constraints(
        &extra.equal_constraints,
        &sets.lines,
        &sets.arcs,
        identities,
    )?;
    parallel::validate_parallel_constraints(&extra.parallel_constraints, &sets.lines, identities)?;
    let perp = &extra.perpendicular_constraints;
    perpendicular::validate_perpendicular_constraints(perp, &sets.lines, identities)?;
    let tan = &extra.tangent_constraints;
    tangent::validate_tangent_constraints(tan, &sets.lines, &sets.arcs, &sets.splines, identities)
}

fn validate_identity(
    seen: &mut BTreeSet<SketchEntityId>,
    id: SketchEntityId,
) -> Result<(), String> {
    if id.0 == 0 || !seen.insert(id) {
        return Err(format!(
            "spatial sketch entity {id:?}: expected a unique nonzero identity"
        ));
    }
    Ok(())
}

fn validate_line_endpoints(
    line: &SpatialSketchLine,
    points: &BTreeSet<SketchEntityId>,
) -> Result<(), String> {
    let [start, end] = line.endpoints;
    if start == end {
        return Err(format!(
            "spatial line {:?} repeats endpoint {start:?}: expected two distinct points",
            line.id
        ));
    }
    for endpoint in line.endpoints {
        if !points.contains(&endpoint) {
            return Err(format!(
                "spatial line {:?} endpoint {endpoint:?}: expected a point in the same sketch",
                line.id
            ));
        }
    }
    Ok(())
}

fn same_slice_by<T>(left: &[T], right: &[T], eq: impl Fn(&T, &T) -> bool) -> bool {
    left.len() == right.len() && left.iter().zip(right).all(|(a, b)| eq(a, b))
}

fn same_point_bits(left: &SpatialSketchPoint, right: &SpatialSketchPoint) -> bool {
    left.id == right.id
        && left
            .position
            .iter()
            .zip(right.position)
            .all(|(a, b)| a.to_bits() == b.to_bits())
}

impl SpatialSketch {
    /// Compare authored coordinates by their exact bits.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_sketch::Sketch3D;
    /// fn check(first: &Sketch3D, second: &Sketch3D) -> bool {
    ///     first.same_recipe(second)
    /// }
    /// ```
    pub fn same_recipe(&self, other: &Self) -> bool {
        self.id == other.id
            && self.name == other.name
            && self.visible == other.visible
            && self.same_primary_geometry_recipe(other)
            && self.same_derived_curves_recipe(other)
            && self.same_constraint_recipe(other)
            && self.same_annotation_recipe(other)
    }

    fn same_primary_geometry_recipe(&self, other: &Self) -> bool {
        self.lines == other.lines
            && self.splines == other.splines
            && self.center_points == other.center_points
            && same_slice_by(&self.arcs, &other.arcs, |a, b| a.same_recipe(b))
            && same_slice_by(&self.helices, &other.helices, |a, b| a.same_recipe(b))
            && same_slice_by(&self.points, &other.points, same_point_bits)
    }

    fn same_derived_curves_recipe(&self, other: &Self) -> bool {
        let (lhs, rhs) = (&self.extended, &other.extended);
        lhs.curves_on_face == rhs.curves_on_face
            && same_slice_by(&lhs.included_curves, &rhs.included_curves, |a, b| {
                a.same_recipe(b)
            })
            && lhs.intersection_curves == rhs.intersection_curves
            && same_slice_by(&lhs.projected_curves, &rhs.projected_curves, |a, b| {
                a.same_recipe(b)
            })
            && self.same_projected_2d_recipe(other)
            && self.same_extra_curves_recipe(other)
    }

    fn same_extra_curves_recipe(&self, other: &Self) -> bool {
        let (lhs, rhs) = (&self.extended, &other.extended);
        lhs.silhouette_curves == rhs.silhouette_curves
            && lhs.planar_point_links == rhs.planar_point_links
            && same_slice_by(&lhs.equation_curves, &rhs.equation_curves, |a, b| {
                a.same_recipe(b)
            })
    }

    fn same_constraint_recipe(&self, other: &Self) -> bool {
        self.constraints == other.constraints
            && self.axis_constraints == other.axis_constraints
            && self.extra_constraints == other.extra_constraints
            && self.extended.on_face_constraints == other.extended.on_face_constraints
            && self.extended.smooth_constraints == other.extended.smooth_constraints
    }

    fn same_annotation_recipe(&self, other: &Self) -> bool {
        same_slice_by(
            &self.length_annotations,
            &other.length_annotations,
            |a, b| a.same_recipe(b),
        ) && same_slice_by(
            &self.radius_annotations,
            &other.radius_annotations,
            |a, b| a.same_recipe(b),
        ) && same_slice_by(
            &self.extended.dimensions,
            &other.extended.dimensions,
            |a, b| a.same_recipe(b),
        )
    }

    /// Return all 3D Fix constraints authored on this spatial sketch.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_sketch::Sketch3D;
    /// fn inspect(sketch: &Sketch3D) {
    ///     let _ = sketch.fix_constraints();
    /// }
    /// ```
    pub fn fix_constraints(&self) -> &[SpatialSketchFixConstraint] {
        &self.extra_constraints.fix_constraints
    }

    /// Return whether `entity` (point, line, or arc) has an active 3D Fix constraint.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_sketch::{Sketch3D, SketchEntityId};
    /// fn inspect(sketch: &Sketch3D) {
    ///     let _ = sketch.is_entity_fixed(SketchEntityId(1));
    /// }
    /// ```
    pub fn is_entity_fixed(&self, entity: SketchEntityId) -> bool {
        self.extra_constraints
            .fix_constraints
            .iter()
            .any(|fix| fix.entity == entity)
    }

    /// Return all 3D Colinear constraints authored on this spatial sketch.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_sketch::Sketch3D;
    /// fn inspect(sketch: &Sketch3D) {
    ///     let _ = sketch.colinear_constraints();
    /// }
    /// ```
    pub fn colinear_constraints(&self) -> &[SpatialSketchColinearConstraint] {
        &self.extra_constraints.colinear_constraints
    }

    /// Return all 3D Equal length/radius constraints authored on this spatial sketch.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_sketch::Sketch3D;
    /// fn inspect(sketch: &Sketch3D) {
    ///     let _ = sketch.equal_constraints();
    /// }
    /// ```
    pub fn equal_constraints(&self) -> &[SpatialSketchEqualConstraint] {
        &self.extra_constraints.equal_constraints
    }

    /// Return all 3D Parallel constraints authored on this spatial sketch.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_sketch::Sketch3D;
    /// fn inspect(sketch: &Sketch3D) {
    ///     let _ = sketch.parallel_constraints();
    /// }
    /// ```
    pub fn parallel_constraints(&self) -> &[SpatialSketchParallelConstraint] {
        &self.extra_constraints.parallel_constraints
    }

    /// Return all 3D Perpendicular constraints authored on this spatial sketch.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_sketch::Sketch3D;
    /// fn inspect(sketch: &Sketch3D) {
    ///     let _ = sketch.perpendicular_constraints();
    /// }
    /// ```
    pub fn perpendicular_constraints(&self) -> &[SpatialSketchPerpendicularConstraint] {
        &self.extra_constraints.perpendicular_constraints
    }

    /// Replace the sketch's axis-alignment constraints while preserving all other geometry.
    ///
    /// # Example
    /// ```no_run
    /// fn f(s: oblikovati_sketch::Sketch3D) { let _ = s.with_axis_constraints(vec![]); }
    /// ```
    pub fn with_axis_constraints(
        mut self,
        axis_constraints: Vec<SpatialSketchAxisConstraint>,
    ) -> Result<Self, String> {
        self.axis_constraints = axis_constraints;
        self.rebuild_validated()
    }

    /// Replace the sketch's helical curves after validating identities and parameters.
    ///
    /// # Example
    /// ```no_run
    /// fn f(s: oblikovati_sketch::Sketch3D) { let _ = s.with_helices(vec![]); }
    /// ```
    pub fn with_helices(mut self, helices: Vec<SpatialSketchHelix>) -> Result<Self, String> {
        self.helices = helices;
        self.rebuild_core_validated()
    }

    /// Replace the sketch's fix constraints while preserving all other geometry.
    ///
    /// # Example
    /// ```no_run
    /// fn f(s: oblikovati_sketch::Sketch3D) { let _ = s.with_fix_constraints(vec![]); }
    /// ```
    pub fn with_fix_constraints(
        mut self,
        fix_constraints: Vec<SpatialSketchFixConstraint>,
    ) -> Result<Self, String> {
        self.extra_constraints.fix_constraints = fix_constraints;
        self.rebuild_core_validated()
    }

    /// Replace points and colinear constraints while preserving all other sketch geometry.
    ///
    /// # Example
    /// ```no_run
    /// fn f(s: oblikovati_sketch::Sketch3D) { let _ = s.with_points_and_colinear_constraints(vec![], vec![]); }
    /// ```
    pub fn with_points_and_colinear_constraints(
        mut self,
        points: Vec<SpatialSketchPoint>,
        colinear_constraints: Vec<SpatialSketchColinearConstraint>,
    ) -> Result<Self, String> {
        self.points = points;
        self.extra_constraints.colinear_constraints = colinear_constraints;
        self.rebuild_core_validated()
    }

    /// Replace points, arcs, and equal constraints while preserving all other sketch geometry.
    ///
    /// # Example
    /// ```no_run
    /// fn f(s: oblikovati_sketch::Sketch3D) { let _ = s.with_points_arcs_and_equal_constraints(vec![], vec![], vec![]); }
    /// ```
    pub fn with_points_arcs_and_equal_constraints(
        mut self,
        points: Vec<SpatialSketchPoint>,
        arcs: Vec<SpatialSketchArc>,
        equal_constraints: Vec<SpatialSketchEqualConstraint>,
    ) -> Result<Self, String> {
        self.points = points;
        self.arcs = arcs;
        self.extra_constraints.equal_constraints = equal_constraints;
        self.rebuild_core_validated()
    }

    /// Replace points and parallel constraints while preserving all other sketch geometry.
    ///
    /// # Example
    /// ```no_run
    /// fn f(s: oblikovati_sketch::Sketch3D) { let _ = s.with_points_and_parallel_constraints(vec![], vec![]); }
    /// ```
    pub fn with_points_and_parallel_constraints(
        mut self,
        points: Vec<SpatialSketchPoint>,
        parallel_constraints: Vec<SpatialSketchParallelConstraint>,
    ) -> Result<Self, String> {
        self.points = points;
        self.extra_constraints.parallel_constraints = parallel_constraints;
        self.rebuild_core_validated()
    }
}

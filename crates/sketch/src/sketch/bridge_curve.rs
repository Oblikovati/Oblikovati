// SPDX-License-Identifier: GPL-2.0-only
//! The ends that a bridge curve connects, and the insertion of the bridge with a Smooth relation at
//! each join.
use super::{
    PlanarConstraint, Sketch2D, SketchConstraintId, SketchEntityId, SketchError, SketchSpline2D,
    SketchSplineKind, bridge_polygon, smooth,
};
use crate::parameter::ParameterCollection;
use oblikovati_solve::nonlinear::{SolveOptions, SolveTermination};

/// The identities of the spline and its two relations; the inner vertices come after them.
const FIRST_VERTEX: usize = 3;
/// The number of identities for a bridge with four vertices, and for one with six.
const SHORT: usize = FIRST_VERTEX + 2;
const LONG: usize = FIRST_VERTEX + 4;

/// The two curves of a bridge, each with a place near the end that the bridge joins.
pub type SketchBridgeSources = [(SketchEntityId, [f64; 2]); 2];

/// One selected open-curve endpoint with the unit outward tangent and the signed curvature there.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SketchBridgeCurveEnd {
    pub curve: SketchEntityId,
    pub endpoint: SketchEntityId,
    pub position: [f64; 2],
    pub outward_tangent: [f64; 2],
    /// Positive when the curve, extended past its end, turns to the left.
    pub curvature: f64,
}

/// Resolve the endpoint of `curve` closest to `pick` along with its shape there.
/// Example: `pick_bridge_curve_end(&sketch, arc_id, [-3.0, -2.0])?`.
pub fn pick_bridge_curve_end(
    sketch: &Sketch2D,
    curve: SketchEntityId,
    pick: [f64; 2],
) -> Result<SketchBridgeCurveEnd, SketchError> {
    let ends = open_curve_ends(sketch, curve)?;
    let places = [
        sketch.point(ends[0])?.position,
        sketch.point(ends[1])?.position,
    ];
    let at_end = distance(pick, places[1]) < distance(pick, places[0]);
    let (outward_tangent, curvature) = smooth::outward_shape(sketch, curve, at_end)?;
    Ok(SketchBridgeCurveEnd {
        curve,
        endpoint: ends[usize::from(at_end)],
        position: places[usize::from(at_end)],
        outward_tangent,
        curvature,
    })
}

fn open_curve_ends(
    sketch: &Sketch2D,
    curve: SketchEntityId,
) -> Result<[SketchEntityId; 2], SketchError> {
    smooth::curve_endpoints(sketch, curve).ok_or_else(|| {
        SketchError::Definition(format!(
            "bridge curve source {curve:?}: expected an open line, arc, or spline with at least 3 points"
        ))
    })
}

impl Sketch2D {
    /// Connect the picked ends of two curves with a control-vertex spline that has a Smooth
    /// relation at both joins. Returns the spline and its vertices.
    ///
    /// A spline with four vertices has no freedom of its own after the two relations. When it can
    /// make the joins, perhaps with a small change of a free fit spline, it is the result.
    /// Otherwise the bridge gets two more vertices, and the two curves stay as they are. The
    /// points in `projected` follow their source in the model, thus the bridge does not move them.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_sketch::{Sketch2D, SketchEntityId};
    /// let mut sketch = Sketch2D::default();
    /// let parameters = oblikovati_parameters::ParameterCollection::new(Default::default());
    /// let mut next = 10u64;
    /// let sources = [(SketchEntityId(1), [1.0, 0.0]), (SketchEntityId(2), [2.0, 1.0])];
    /// let _ = sketch.insert_bridge_curve(sources, false, (&parameters, &[]), || {
    ///     next += 1;
    ///     Ok(SketchEntityId(next))
    /// });
    /// ```
    pub fn insert_bridge_curve(
        &mut self,
        sources: SketchBridgeSources,
        construction: bool,
        context: (&ParameterCollection<u64>, &[SketchEntityId]),
        mut alloc: impl FnMut() -> Result<SketchEntityId, SketchError>,
    ) -> Result<(SketchEntityId, Vec<SketchEntityId>), SketchError> {
        let ends = self.bridge_ends(sources)?;
        let ids = (0..LONG).map(|_| alloc()).collect::<Result<Vec<_>, _>>()?;
        let (short, long) = (&ids[..SHORT], bridge_polygon::long(ends));
        let (mut made, ids) = match self.short_bridge(ends, sources, short, context) {
            Some(settled) => (settled, short),
            None => (self.with_bridge(ends, &long, &ids)?, &ids[..]),
        };
        if construction {
            made.set_curve_construction(&ids[..1], true)?;
        }
        *self = made;
        Ok((ids[0], bridge_vertices(ends, ids)))
    }

    fn bridge_ends(
        &self,
        [first, second]: SketchBridgeSources,
    ) -> Result<[SketchBridgeCurveEnd; 2], SketchError> {
        if first.0 == second.0 {
            return Err(SketchError::Definition(format!(
                "bridge curve source {:?}: expected two distinct open curves",
                first.0
            )));
        }
        let ends = [
            pick_bridge_curve_end(self, first.0, first.1)?,
            pick_bridge_curve_end(self, second.0, second.1)?,
        ];
        require_gap(ends)?;
        Ok(ends)
    }

    /// This sketch with a bridge through the `inner` vertices and its two relations.
    fn with_bridge(
        &self,
        ends: [SketchBridgeCurveEnd; 2],
        inner: &[[f64; 2]],
        ids: &[SketchEntityId],
    ) -> Result<Self, SketchError> {
        let mut made = self.clone();
        for (id, place) in ids[FIRST_VERTEX..].iter().zip(inner) {
            made.add_point(*id, *place)?;
        }
        let vertices = bridge_vertices(ends, ids);
        let spline = SketchSpline2D::new(ids[0], vertices, false, SketchSplineKind::Control)?;
        made.add_spline(spline)?;
        for (id, end) in ids[1..FIRST_VERTEX].iter().zip(ends) {
            let curves = [end.curve, ids[0]];
            let relation = PlanarConstraint::Smooth { curves };
            made.add_constraint(SketchConstraintId(id.0), relation)?;
        }
        Ok(made)
    }

    /// The bridge with four vertices, when there is one without a loop.
    fn short_bridge(
        &self,
        ends: [SketchBridgeCurveEnd; 2],
        sources: SketchBridgeSources,
        ids: &[SketchEntityId],
        context: (&ParameterCollection<u64>, &[SketchEntityId]),
    ) -> Option<Self> {
        self.bridge_beside_fixed_curves(ends, ids, context.0)
            .or_else(|| self.bridge_with_adapted_fit(ends, sources, ids, context))
    }

    /// A bridge with four vertices between curves that do not move.
    fn bridge_beside_fixed_curves(
        &self,
        ends: [SketchBridgeCurveEnd; 2],
        ids: &[SketchEntityId],
        parameters: &ParameterCollection<u64>,
    ) -> Option<Self> {
        let seed = self.with_bridge(ends, &bridge_polygon::short(ends), ids);
        seed.ok()?.settle_joins(ends, (ids, &[]), parameters)
    }

    /// A bridge with four vertices that also changes the free fit splines near their joins. The
    /// search starts with fit points that lead straight to the other curve: from there it needs
    /// only a small change, and from the original points it can end at a bridge with a loop.
    fn bridge_with_adapted_fit(
        &self,
        ends: [SketchBridgeCurveEnd; 2],
        sources: SketchBridgeSources,
        ids: &[SketchEntityId],
        (parameters, projected): (&ParameterCollection<u64>, &[SketchEntityId]),
    ) -> Option<Self> {
        let movable = ends.map(|end| self.fit_points_beside(end, projected));
        let [first, second] = ends.map(|end| end.position);
        let mut adapted = self.clone();
        for (points, way) in movable.iter().zip([[first, second], [second, first]]) {
            adapted.lead_straight(points.first(), way)?;
        }
        let adapts = movable.each_ref().map(|points| !points.is_empty());
        let ends = adapted.bridge_ends(sources).ok()?;
        let start = bridge_polygon::reaching(ends, adapts);
        let seed = adapted.with_bridge(ends, &start, ids).ok()?;
        seed.settle_joins(ends, (ids, &movable.concat()), parameters)
    }

    /// Put the fit point `nearest` behind the end `from`, on the line from the other end `to`. It
    /// keeps its distance to the end.
    fn lead_straight(
        &mut self,
        nearest: Option<&SketchEntityId>,
        [from, to]: [[f64; 2]; 2],
    ) -> Option<()> {
        let Some(&nearest) = nearest else {
            return Some(());
        };
        let span = distance(self.point(nearest).ok()?.position, from);
        let back = span / distance(from, to);
        let straight = [0, 1].map(|axis| from[axis] - (to[axis] - from[axis]) * back);
        self.set_position(nearest, straight).ok()
    }

    /// Solve the two joins of a bridge with four vertices. Only its inner vertices and `movable`
    /// can move. `None` when there is no such bridge without a loop.
    fn settle_joins(
        &self,
        ends: [SketchBridgeCurveEnd; 2],
        (ids, movable): (&[SketchEntityId], &[SketchEntityId]),
        parameters: &ParameterCollection<u64>,
    ) -> Option<Self> {
        let inner = &ids[FIRST_VERTEX..];
        let is_held = |id| !inner.contains(&id) && !movable.contains(&id);
        let points = self.points().iter().copied();
        let held: Vec<_> = points.filter(|point| is_held(point.id)).collect();
        let options = SolveOptions::default();
        let solved = self.solve_with_grounded_points(parameters, &held, options, || false);
        let outcome = solved.ok()?;
        let converged = outcome.numerical().termination == SolveTermination::Converged;
        let settled = converged.then(|| outcome.into_candidate())?;
        let place = |id| settled.point(id).ok().map(|point| point.position);
        let places = [place(inner[0])?, place(inner[1])?];
        bridge_polygon::is_regular(ends, places).then_some(settled)
    }

    /// The one or two inner fit points beside `end`, from the nearest one. A different curve and a
    /// projected spline have none, because they do not follow the bridge.
    fn fit_points_beside(
        &self,
        end: SketchBridgeCurveEnd,
        projected: &[SketchEntityId],
    ) -> Vec<SketchEntityId> {
        let is_free = |id: &SketchEntityId| !projected.contains(id) && !self.point_is_held(*id);
        let spline = self.spline(end.curve).ok();
        let points = spline.map(|spline| inner_points_from(spline, end.endpoint));
        let points = points.unwrap_or_default().into_iter();
        points.take(2).take_while(is_free).collect()
    }

    fn point_is_held(&self, point: SketchEntityId) -> bool {
        self.constraints().iter().any(|row| match &row.relation {
            PlanarConstraint::Fix { point: held, .. } => *held == point,
            PlanarConstraint::Ground { points } => points.iter().any(|held| held.id == point),
            _ => false,
        })
    }
}

/// The inner points of a fit spline, from the one beside `endpoint`.
fn inner_points_from(spline: &SketchSpline2D, endpoint: SketchEntityId) -> Vec<SketchEntityId> {
    let (SketchSplineKind::Fit { .. }, [first, inner @ .., _]) = (spline.kind(), spline.points())
    else {
        return Vec::new();
    };
    let mut points = inner.to_vec();
    if *first != endpoint {
        points.reverse();
    }
    points
}

fn require_gap(ends: [SketchBridgeCurveEnd; 2]) -> Result<(), SketchError> {
    let length = distance(ends[0].position, ends[1].position);
    if length.is_finite() && length > crate::tolerances::DIRECTION_TOL {
        return Ok(());
    }
    Err(SketchError::Definition(format!(
        "bridge curve chord {length}: expected distinct non-coincident endpoints"
    )))
}

fn bridge_vertices(
    [first, second]: [SketchBridgeCurveEnd; 2],
    ids: &[SketchEntityId],
) -> Vec<SketchEntityId> {
    let inner = ids[FIRST_VERTEX..].iter().copied();
    std::iter::once(first.endpoint)
        .chain(inner)
        .chain([second.endpoint])
        .collect()
}

fn distance(a: [f64; 2], b: [f64; 2]) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

#[cfg(test)]
#[path = "bridge_curve_tests.rs"]
mod tests;

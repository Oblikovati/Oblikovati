// SPDX-License-Identifier: GPL-2.0-only
//! Which point or curve of a 3D sketch is at the cursor (#4308).

use super::spatial::SpatialStrokes;
use crate::{
    document_sketch::{DocumentSketchId, DocumentSketches},
    kernel::SketchKernelService,
    spatial_sketch::SpatialSketch,
};

/// Chords this near to a curve are exact enough for a click of some pixels.
const PICK_DEFLECTION: f64 = 0.01;

/// The identity of a point or a curve, and its position that is nearest to the view line.
type SpatialHit = (u64, [f64; 3]);

impl DocumentSketches {
    /// The curve of the edited 3D sketch that is nearest to a view line, or the one of all visible
    /// 3D sketches when no 3D sketch is open. The dimensions, the relations, and the changes of an
    /// entity are possible only in the edited sketch, thus it hides the other ones.
    /// `near` gives the distance of a position from the line when a click there selects it.
    ///
    /// # Example
    /// ```
    /// use oblikovati_sketch::DocumentSketches;
    /// let sketches = DocumentSketches::default();
    /// let line = [[0.0, 0.0, 9.0], [0.0, 0.0, -1.0]];
    /// assert!(sketches.spatial_curve_at(line, |_| Some(0.0)).is_none());
    /// ```
    pub fn spatial_curve_at(
        &self,
        line: [[f64; 3]; 2],
        near: impl Fn([f64; 3]) -> Option<f64>,
    ) -> Option<SpatialHit> {
        let all = self.spatial_sketches();
        let edited = all.iter().find(|it| it.editing());
        let shown = all.iter().filter(|it| edited.is_none() && it.visible());
        let hits = edited.into_iter().chain(shown);
        let hits = hits.flat_map(|sketch| curve_hits(sketch, line, &near));
        nearest(hits.map(|row| (row.distance, row.hit)).collect())
    }

    /// All curves of the edited 3D sketch within `near`: first the curves that end there, the
    /// newest one first, and then the other ones, the nearest one first.
    ///
    /// # Example
    /// ```
    /// use oblikovati_sketch::DocumentSketches;
    /// let sketches = DocumentSketches::default();
    /// let line = [[0.0, 0.0, 9.0], [0.0, 0.0, -1.0]];
    /// assert!(sketches.spatial_curves_at(line, |_| Some(0.0)).is_empty());
    /// ```
    pub fn spatial_curves_at(
        &self,
        line: [[f64; 3]; 2],
        near: impl Fn([f64; 3]) -> Option<f64>,
    ) -> Vec<SpatialHit> {
        let Some(sketch) = self.spatial_sketches().iter().find(|it| it.editing()) else {
            return Vec::new();
        };
        in_pick_order(curve_hits(sketch, line, &near))
    }

    /// The dotted axis segment of a helical curve in the edited 3D sketch nearest to `line`.
    ///
    /// # Example
    /// ```
    /// use oblikovati_sketch::DocumentSketches;
    /// let sketches = DocumentSketches::default();
    /// let line = [[0.0, 0.0, 9.0], [0.0, 0.0, -1.0]];
    /// assert!(sketches.spatial_helix_axis_at(line, |_| Some(0.0)).is_none());
    /// ```
    pub fn spatial_helix_axis_at(
        &self,
        line: [[f64; 3]; 2],
        near: impl Fn([f64; 3]) -> Option<f64>,
    ) -> Option<SpatialHit> {
        let sketch = self.spatial_sketches().iter().find(|it| it.editing())?;
        let hits = sketch.helices().iter().filter_map(|helix| {
            let at =
                SketchKernelService::nearest_on_segment(line, helix.axis_start, helix.axis_end);
            Some((near(at)?, (helix.id.0, at)))
        });
        nearest(hits.collect())
    }

    /// The visible control polygon segment of a CV spline in the edited 3D sketch nearest to `line`.
    ///
    /// # Example
    /// ```
    /// use oblikovati_sketch::DocumentSketches;
    /// let sketches = DocumentSketches::default();
    /// let line = [[0.0, 0.0, 9.0], [0.0, 0.0, -1.0]];
    /// assert!(sketches.spatial_spline_polygon_at(line, |_| Some(0.0)).is_none());
    /// ```
    pub fn spatial_spline_polygon_at(
        &self,
        line: [[f64; 3]; 2],
        near: impl Fn([f64; 3]) -> Option<f64>,
    ) -> Option<SpatialHit> {
        let sketch = self.spatial_sketches().iter().find(|it| it.editing())?;
        let mut hits = Vec::new();
        for spline in sketch
            .splines()
            .iter()
            .filter(|s| !s.is_interpolation() && s.polygon_visible)
        {
            let Some(pos) = sketch.spline_control_positions(spline) else {
                continue;
            };
            push_segment_hits(&mut hits, spline.id.0, &pos, line, &near);
        }
        nearest(hits)
    }

    /// An active tangent handle segment of an interpolation spline in the edited 3D sketch.
    ///
    /// # Example
    /// ```
    /// use oblikovati_sketch::DocumentSketches;
    /// let sketches = DocumentSketches::default();
    /// let line = [[0.0, 0.0, 9.0], [0.0, 0.0, -1.0]];
    /// assert!(sketches.spatial_spline_handle_at(line, |_| Some(0.0)).is_none());
    /// ```
    pub fn spatial_spline_handle_at(
        &self,
        line: [[f64; 3]; 2],
        near: impl Fn([f64; 3]) -> Option<f64>,
    ) -> Option<SpatialHit> {
        let sketch = self.spatial_sketches().iter().find(|it| it.editing())?;
        let mut hits = Vec::new();
        for handle in sketch.spline_handles() {
            let Some(seg) = spline_handle_segment(sketch, handle) else {
                continue;
            };
            push_segment_hits(&mut hits, handle.id.0, &seg, line, &near);
        }
        nearest(hits)
    }

    /// The chords of one curve of the edited 3D sketch or of a visible one; `None` when these
    /// sketches have no such curve.
    ///
    /// # Example
    /// ```
    /// use oblikovati_sketch::DocumentSketches;
    /// assert!(DocumentSketches::default().spatial_curve_path(1).is_none());
    /// ```
    pub fn spatial_curve_path(&self, id: u64) -> Option<Vec<[f64; 3]>> {
        let shown = self.spatial_sketches().iter();
        let mut shown = shown.filter(|sketch| sketch.editing() || sketch.visible());
        shown.find_map(|sketch| sketch.curve_path(id, PICK_DEFLECTION))
    }

    /// The chords of each curve of the 3D sketch `id`; `None` when no 3D sketch has this identity.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentSketchId;
    /// use oblikovati_sketch::DocumentSketches;
    /// let sketches = DocumentSketches::default();
    /// assert!(sketches.spatial_sketch_paths(DocumentSketchId(1)).is_none());
    /// ```
    pub fn spatial_sketch_paths(&self, id: DocumentSketchId) -> Option<Vec<Vec<[f64; 3]>>> {
        let strokes = SpatialStrokes::capture(self.spatial(id)?).strokes(PICK_DEFLECTION);
        Some(
            strokes
                .into_iter()
                .filter_map(|(_, path)| path.ok())
                .collect(),
        )
    }

    /// The point of a visible 3D sketch that is nearest to a view line; `near` is as in
    /// [`Self::spatial_curve_at`].
    ///
    /// # Example
    /// ```
    /// use oblikovati_sketch::DocumentSketches;
    /// assert!(DocumentSketches::default().spatial_point_at(|_| Some(0.0)).is_none());
    /// ```
    pub fn spatial_point_at(&self, near: impl Fn([f64; 3]) -> Option<f64>) -> Option<SpatialHit> {
        let shown = self.spatial_sketches().iter().filter(|it| it.visible());
        let points = shown.flat_map(|sketch| {
            sketch
                .points()
                .iter()
                .filter(move |p| !sketch.is_hidden_spline_interior_vertex(p.id))
        });
        let hits = points.filter_map(|point| {
            let distance = near(point.position)?;
            Some((distance, (point.id.0, point.position)))
        });
        nearest(hits.collect())
    }

    /// Visible planar sketch curves intersected by `line` within `near`, for cross-sketch
    /// Select Other disambiguation while editing a 3D sketch.
    ///
    /// # Example
    /// ```
    /// use oblikovati_sketch::DocumentSketches;
    /// let sketches = DocumentSketches::default();
    /// let line = [[0.0, 0.0, 9.0], [0.0, 0.0, -1.0]];
    /// assert!(sketches.visible_planar_curves_at(line, |_| Some(0.0)).is_empty());
    /// ```
    pub fn visible_planar_curves_at(
        &self,
        line: [[f64; 3]; 2],
        near: impl Fn([f64; 3]) -> Option<f64>,
    ) -> Vec<(DocumentSketchId, String, u64)> {
        self.visible_planar_curves_with_planes_at(line, None, near)
    }

    /// Visible planar sketch curves intersected by `line` within `near`, resolving custom work
    /// planes and face placements through `planes` when supplied.
    ///
    /// # Examples
    /// ```
    /// use oblikovati_sketch::DocumentSketches;
    /// let sketches = DocumentSketches::default();
    /// let line = [[0.0, 0.0, 9.0], [0.0, 0.0, -1.0]];
    /// assert!(sketches.visible_planar_curves_with_planes_at(line, None, |_| Some(0.0)).is_empty());
    /// ```
    pub fn visible_planar_curves_with_planes_at(
        &self,
        line: [[f64; 3]; 2],
        planes: Option<&dyn crate::document_sketch::SketchPlaneResolver>,
        near: impl Fn([f64; 3]) -> Option<f64>,
    ) -> Vec<(DocumentSketchId, String, u64)> {
        let mut out = Vec::new();
        for placed in self.sketches() {
            if !placed.visible() {
                continue;
            }
            let Some(plane) = resolved_planar_plane(placed, planes) else {
                continue;
            };
            if let Some(entity_id) = nearest_planar_line_in(placed.geometry(), plane, line, &near) {
                out.push((placed.id(), placed.name().to_owned(), entity_id));
            }
        }
        out
    }

    /// Visible planar sketch points within `near`, resolving custom work planes through `planes`
    /// when supplied.
    ///
    /// # Examples
    /// ```
    /// use oblikovati_sketch::DocumentSketches;
    /// let sketches = DocumentSketches::default();
    /// assert!(sketches.visible_planar_points_at(None, |_| Some(0.0)).is_empty());
    /// ```
    pub fn visible_planar_points_at(
        &self,
        planes: Option<&dyn crate::document_sketch::SketchPlaneResolver>,
        near: impl Fn([f64; 3]) -> Option<f64>,
    ) -> Vec<(DocumentSketchId, String, u64, [f64; 3])> {
        let mut out = Vec::new();
        for placed in self.sketches() {
            if !placed.visible() {
                continue;
            }
            let Some(plane) = resolved_planar_plane(placed, planes) else {
                continue;
            };
            if let Some((eid, at)) = nearest_planar_point_in(placed.geometry(), plane, &near) {
                out.push((placed.id(), placed.name().to_owned(), eid, at));
            }
        }
        out
    }
}

fn nearest_planar_point_in(
    sketch: &crate::sketch::Sketch2D,
    plane: crate::sketch::SketchPlane,
    near: &impl Fn([f64; 3]) -> Option<f64>,
) -> Option<(u64, [f64; 3])> {
    sketch
        .points()
        .iter()
        .filter_map(|pt| {
            let world = plane.to_model(pt.position).ok()?;
            Some((near(world)?, pt.id.0, world))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, id, world)| (id, world))
}

fn resolved_planar_plane(
    placed: &crate::document_sketch::PlacedSketch,
    planes: Option<&dyn crate::document_sketch::SketchPlaneResolver>,
) -> Option<crate::sketch::SketchPlane> {
    use crate::document_sketch::SketchPlacement;
    match placed.placement() {
        SketchPlacement::Fixed(plane) => Some(plane),
        SketchPlacement::OriginPlane(origin) => {
            Some(crate::sketch::SketchPlane::from_origin(origin))
        }
        SketchPlacement::WorkPlane(_) | SketchPlacement::Face(_) => placed.plane(planes).ok(),
        SketchPlacement::WrappedCylinder(_) => None,
    }
}

fn nearest_planar_line_in(
    sketch: &crate::sketch::Sketch2D,
    plane: crate::sketch::SketchPlane,
    line: [[f64; 3]; 2],
    near: &impl Fn([f64; 3]) -> Option<f64>,
) -> Option<u64> {
    sketch
        .lines()
        .iter()
        .filter_map(|seg| {
            let [a, b] = planar_segment_3d(sketch, plane, seg.endpoints)?;
            let dist = near(SketchKernelService::nearest_on_segment(line, a, b))?;
            Some((dist, seg.id.0))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, id)| id)
}

fn planar_segment_3d(
    sketch: &crate::sketch::Sketch2D,
    plane: crate::sketch::SketchPlane,
    endpoints: [crate::sketch::SketchEntityId; 2],
) -> Option<[[f64; 3]; 2]> {
    let a = plane
        .to_model(sketch.point(endpoints[0]).ok()?.position)
        .ok()?;
    let b = plane
        .to_model(sketch.point(endpoints[1]).ok()?.position)
        .ok()?;
    Some([a, b])
}

fn nearest(hits: Vec<(f64, SpatialHit)>) -> Option<SpatialHit> {
    let first = hits.into_iter().min_by(|a, b| a.0.total_cmp(&b.0));
    first.map(|(_, hit)| hit)
}

struct CurveHit {
    distance: f64,
    hit: SpatialHit,
    ends_here: bool,
}

/// A curve without a shape is not drawn, thus no click can find it.
fn curve_hits(
    sketch: &SpatialSketch,
    line: [[f64; 3]; 2],
    near: &impl Fn([f64; 3]) -> Option<f64>,
) -> Vec<CurveHit> {
    let strokes = SpatialStrokes::capture(sketch).strokes(PICK_DEFLECTION);
    let drawn = strokes
        .into_iter()
        .filter_map(|(id, path)| Some((id.0, path.ok()?)));
    let hits = drawn.filter_map(|(id, path)| curve_hit(id, &path, line, near));
    hits.collect()
}

fn curve_hit(
    id: u64,
    path: &[[f64; 3]],
    line: [[f64; 3]; 2],
    near: &impl Fn([f64; 3]) -> Option<f64>,
) -> Option<CurveHit> {
    let places = path
        .windows(2)
        .map(|pair| SketchKernelService::nearest_on_segment(line, pair[0], pair[1]));
    let hits = places.filter_map(|at| Some((near(at)?, at)));
    let (distance, at) = hits.min_by(|a, b| a.0.total_cmp(&b.0))?;
    let ends = [path.first(), path.last()];
    let ends_here = ends.into_iter().flatten().any(|end| near(*end).is_some());
    Some(CurveHit {
        distance,
        hit: (id, at),
        ends_here,
    })
}

/// At a common end, the distances of the curves differ only by a part of a pixel, thus they tell
/// nothing.
fn in_pick_order(mut hits: Vec<CurveHit>) -> Vec<SpatialHit> {
    hits.sort_by(|a, b| match (a.ends_here, b.ends_here) {
        (true, true) => b.hit.0.cmp(&a.hit.0),
        (false, false) => a.distance.total_cmp(&b.distance),
        (first, second) => second.cmp(&first),
    });
    hits.into_iter().map(|row| row.hit).collect()
}

fn push_segment_hits(
    hits: &mut Vec<(f64, SpatialHit)>,
    id: u64,
    pts: &[[f64; 3]],
    line: [[f64; 3]; 2],
    near: &impl Fn([f64; 3]) -> Option<f64>,
) {
    for pair in pts.windows(2) {
        let at = SketchKernelService::nearest_on_segment(line, pair[0], pair[1]);
        hits.extend(near(at).map(|d| (d, (id, at))));
    }
}

fn spline_handle_segment(
    sketch: &SpatialSketch,
    handle: &crate::spatial_sketch::SpatialSplineHandle,
) -> Option<[[f64; 3]; 2]> {
    let spline = sketch.splines().iter().find(|s| s.id == handle.spline)?;
    let positions = sketch.spline_control_positions(spline)?;
    let origin = *positions.get(handle.fit_point_index)?;
    let half = handle.weight.max(1.0);
    let a = std::array::from_fn(|i| origin[i] - handle.tangent[i] * half);
    let b = std::array::from_fn(|i| origin[i] + handle.tangent[i] * half);
    Some([a, b])
}

impl SpatialSketch {
    /// The chords of each curve that has a shape. One read for all is faster than one for each.
    pub(crate) fn curve_paths(&self) -> std::collections::BTreeMap<u64, Vec<[f64; 3]>> {
        let strokes = SpatialStrokes::capture(self).strokes(PICK_DEFLECTION);
        let shown = strokes.into_iter();
        shown
            .filter_map(|(entity, path)| Some((entity.0, path.ok()?)))
            .collect()
    }

    /// The points of one curve, with a chord height of at most `deflection` cm on round curves;
    /// `None` when the sketch has no such curve or the curve has no shape.
    ///
    /// # Example
    /// ```no_run
    /// fn f(s: &oblikovati_sketch::Sketch3D) { let _ = s.curve_path(3, 1e-3); }
    /// ```
    pub fn curve_path(&self, id: u64, deflection: f64) -> Option<Vec<[f64; 3]>> {
        let strokes = SpatialStrokes::capture(self).strokes(deflection);
        let curve = strokes.into_iter().find(|(entity, _)| entity.0 == id)?;
        curve.1.ok()
    }
}

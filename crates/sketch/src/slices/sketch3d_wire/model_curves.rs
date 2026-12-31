// SPDX-License-Identifier: GPL-2.0-only
//! Curves that the host reads from the curved faces and edges of the model (#4426).

use super::{
    host_context::{ResolvedPlane, SpatialEdgeCurve},
    surface_curves::{commit_surface_curve, nearest_axis_dir, next_ordinal},
    *,
};
use crate::spatial_sketch::{
    SpatialProjectDirection, SpatialProjectFacePlane, SpatialProjectOutputMode, SpatialSketchArc,
    SpatialSketchCircle, SpatialSketchCurveOnFace, SpatialSketchIncludedCurve,
    SpatialSketchIntersectionCurve, SpatialSketchProjectedCurve, SpatialSketchRecipe,
};
use crate::tolerances::GEOMETRIC_COINCIDENCE_TOL;

type Vec3 = [f64; 3];

impl SpatialSketch {
    /// Add the result of a `sketch3d.addSurfaceCurve` request on a curved face. The host computes
    /// `paths`, because only the evaluated part has the surface. `face_index` is the number of
    /// the face. The path of a curve on a face has the same number of spans between two `[u, v]`
    /// pairs of the request. An intersection can have more than one path; the reply names the last one.
    ///
    /// # Example
    /// ```
    /// use oblikovati_api::wire::AddSketch3DSurfaceCurveArgs;
    /// use oblikovati_foundation::RecipeIdAllocator;
    /// use oblikovati_sketch::{DocumentSketches, Sketch3D};
    /// let (mut sketches, mut ids) = (DocumentSketches::default(), RecipeIdAllocator::default());
    /// let request = AddSketch3DSurfaceCurveArgs { kind: "intersection".into(), ..Default::default() };
    /// let refused = Sketch3D::add_face_curves(&mut sketches, &mut ids, &request, 0, vec![]);
    /// assert!(refused.is_err(), "the document has no 3D sketch");
    /// ```
    pub fn add_face_curves(
        sketches: &mut DocumentSketches,
        ids: &mut RecipeIdAllocator,
        request: &AddSketch3DSurfaceCurveArgs,
        face_index: usize,
        paths: Vec<Vec<Vec3>>,
    ) -> Result<Vec<u8>, Error> {
        let mut recipe = spatial_at(sketches, request.sketch_index)?.recipe();
        let mut last = None;
        for path in paths {
            last = Some(match request.kind.as_str() {
                "intersection" => push_intersection(&mut recipe, ids, path)?,
                "projectToSurface" => push_projection(&mut recipe, ids, request, path)?,
                "onFace" => push_on_face(&mut recipe, ids, request, face_index, path)?,
                other => return Err(refused(other, "no curve on a curved face")),
            });
        }
        let last = last.ok_or_else(|| refused(&request.kind, "the surfaces do not meet"))?;
        commit_surface_curve(sketches, &recipe, last.0, request.kind.clone())
    }
}

fn refused(kind: &str, cause: &str) -> Error {
    Error(format!("sketch3d.addSurfaceCurve: {kind:?}: {cause}"))
}

fn push_intersection(
    recipe: &mut SpatialSketchRecipe,
    ids: &mut RecipeIdAllocator,
    path: Vec<Vec3>,
) -> Result<SketchEntityId, Error> {
    let endpoints = push_ends(recipe, ids, &path)?;
    let id = alloc_entity_id(ids)?;
    let curves = &mut recipe.intersection_curves;
    curves.push(SpatialSketchIntersectionCurve {
        id,
        endpoints,
        // A straight curve needs only its ends, thus it moves with its points.
        path: if path.len() > 2 { path } else { Vec::new() },
        construction: false,
    });
    Ok(id)
}

fn push_projection(
    recipe: &mut SpatialSketchRecipe,
    ids: &mut RecipeIdAllocator,
    request: &AddSketch3DSurfaceCurveArgs,
    projected_points: Vec<Vec3>,
) -> Result<SketchEntityId, Error> {
    let (output_mode, direction) = projection_mode_and_dir(request);
    let id = alloc_entity_id(ids)?;
    let ordinal = next_ordinal(recipe.projected_curves.iter().map(|c| c.ordinal));
    recipe.projected_curves.push(SpatialSketchProjectedCurve {
        id,
        ordinal,
        face: None,
        source_line: SketchEntityId(request.source_entity_id),
        output_mode,
        direction,
        projected_points,
    });
    Ok(id)
}

fn projection_mode_and_dir(
    request: &AddSketch3DSurfaceCurveArgs,
) -> (
    SpatialProjectOutputMode,
    Option<crate::spatial_sketch::SpatialProjectDirection>,
) {
    let output_mode = match request.projection_type.as_str() {
        "alongVector" => SpatialProjectOutputMode::AlongVector,
        "wrap" => SpatialProjectOutputMode::WrapToSurface,
        _ => SpatialProjectOutputMode::ClosestPoint,
    };
    let along = request.project_direction.as_deref().unwrap_or_default();
    let along = <Vec3>::try_from(along).unwrap_or([0.0, 0.0, 1.0]);
    let dir =
        (output_mode == SpatialProjectOutputMode::AlongVector).then(|| nearest_axis_dir(along));
    (output_mode, dir)
}

fn push_on_face(
    recipe: &mut SpatialSketchRecipe,
    ids: &mut RecipeIdAllocator,
    request: &AddSketch3DSurfaceCurveArgs,
    face_index: usize,
    path: Vec<Vec3>,
) -> Result<SketchEntityId, Error> {
    let fit_points = push_on_face_fits(recipe, ids, request, &path)?;
    let id = alloc_entity_id(ids)?;
    let ordinal = next_ordinal(recipe.curves_on_face.iter().map(|c| c.ordinal));
    recipe.curves_on_face.push(build_curve_on_face(
        (id, ordinal, face_index),
        fit_points,
        path,
    ));
    Ok(id)
}

fn build_curve_on_face(
    (id, ordinal, face_index): (SketchEntityId, u64, usize),
    fit_points: Vec<SketchEntityId>,
    path: Vec<Vec3>,
) -> SpatialSketchCurveOnFace {
    SpatialSketchCurveOnFace {
        id,
        ordinal,
        face_index,
        fit_points,
        closed: false,
        link_broken: false,
        construction: false,
        path,
    }
}

fn push_on_face_fits(
    recipe: &mut SpatialSketchRecipe,
    ids: &mut RecipeIdAllocator,
    request: &AddSketch3DSurfaceCurveArgs,
    path: &[Vec3],
) -> Result<Vec<SketchEntityId>, Error> {
    // The path has the same number of spans between two `[u, v]` pairs of the request.
    let pairs = request.uv.as_deref().unwrap_or_default().len() / 2;
    let spans = pairs.saturating_sub(1).max(1);
    let step = (path.len().saturating_sub(1) / spans).max(1);
    path.iter()
        .step_by(step)
        .map(|at| push_new_point(recipe, ids, *at))
        .collect()
}

/// Include a curved edge: a round edge as an exact circle or arc, another edge as its path.
pub(super) fn include_edge_curve(
    recipe: &mut SpatialSketchRecipe,
    ids: &mut RecipeIdAllocator,
    curve: SpatialEdgeCurve,
    reference: &str,
) -> Result<u64, Error> {
    let (Some(first), Some(last)) = (curve.path.first(), curve.path.last()) else {
        return Err(Error(format!(
            "sketch3d.include: edge {reference:?} has no points"
        )));
    };
    match curve.round {
        Some(round) if distance(*first, *last) <= GEOMETRIC_COINCIDENCE_TOL => {
            push_circle(recipe, ids, round, *first)
        }
        Some(round) => push_arc(recipe, ids, round, [*first, *last]),
        None => push_sampled_edge(recipe, ids, curve.path, reference),
    }
}

fn push_circle(
    recipe: &mut SpatialSketchRecipe,
    ids: &mut RecipeIdAllocator,
    [center, normal]: [Vec3; 2],
    start: Vec3,
) -> Result<u64, Error> {
    let id = alloc_entity_id(ids)?;
    let across = std::array::from_fn(|i| start[i] - center[i]);
    let radius = distance(start, center);
    let circle = SpatialSketchCircle::from_center_normal_x_axis_radius(
        id,
        center,
        normal,
        Some(across),
        radius,
        true,
    );
    recipe.circles.push(circle.map_err(Error)?);
    Ok(id.0)
}

fn push_arc(
    recipe: &mut SpatialSketchRecipe,
    ids: &mut RecipeIdAllocator,
    [center, normal]: [Vec3; 2],
    [start, end]: [Vec3; 2],
) -> Result<u64, Error> {
    let radius = distance(start, center);
    let sweep = counterclockwise_angle(normal, center, [start, end]);
    let pts = push_point_triple(recipe, ids, [center, start, end])?;
    let id = alloc_entity_id(ids)?;
    recipe
        .arcs
        .push(build_construction_arc(id, pts, normal, radius, sweep));
    Ok(id.0)
}

fn build_construction_arc(
    id: SketchEntityId,
    [center, start, end]: [SketchEntityId; 3],
    normal: Vec3,
    radius: f64,
    sweep_radians: f64,
) -> SpatialSketchArc {
    SpatialSketchArc {
        id,
        center,
        start,
        end,
        normal,
        radius,
        sweep_radians,
        construction: true,
    }
}

fn push_point_triple(
    recipe: &mut SpatialSketchRecipe,
    ids: &mut RecipeIdAllocator,
    [a, b, c]: [Vec3; 3],
) -> Result<[SketchEntityId; 3], Error> {
    Ok([
        push_new_point(recipe, ids, a)?,
        push_new_point(recipe, ids, b)?,
        push_new_point(recipe, ids, c)?,
    ])
}

fn push_sampled_edge(
    recipe: &mut SpatialSketchRecipe,
    ids: &mut RecipeIdAllocator,
    samples: Vec<Vec3>,
    reference: &str,
) -> Result<u64, Error> {
    let endpoints = push_ends(recipe, ids, &samples)?;
    let id = alloc_entity_id(ids)?;
    recipe.included_curves.push(SpatialSketchIncludedCurve {
        id,
        endpoints,
        samples,
        source_edge_key: reference.as_bytes().to_vec(),
        link_broken: false,
        construction: true,
    });
    Ok(id.0)
}

fn push_ends(
    recipe: &mut SpatialSketchRecipe,
    ids: &mut RecipeIdAllocator,
    path: &[Vec3],
) -> Result<[SketchEntityId; 2], Error> {
    let [first, .., last] = path else {
        return Err(Error(format!(
            "3D sketch curve of {} points: expected two or more",
            path.len()
        )));
    };
    Ok([
        push_new_point(recipe, ids, *first)?,
        push_new_point(recipe, ids, *last)?,
    ])
}

/// The angle in `(0, 2 pi)` from `start` to `end`, counterclockwise about the unit `normal`.
fn counterclockwise_angle(normal: Vec3, center: Vec3, [start, end]: [Vec3; 2]) -> f64 {
    use crate::vec3::{cross, dot};
    let from: Vec3 = std::array::from_fn(|i| start[i] - center[i]);
    let to: Vec3 = std::array::from_fn(|i| end[i] - center[i]);
    let angle = dot(cross(from, to), normal).atan2(dot(from, to));
    angle.rem_euclid(std::f64::consts::TAU)
}

fn distance(a: Vec3, b: Vec3) -> f64 {
    let gap: Vec3 = std::array::from_fn(|i| a[i] - b[i]);
    crate::vec3::dot(gap, gap).sqrt()
}

pub(super) fn build_projected_curve(
    (id, ordinal, source_line): (SketchEntityId, u64, SketchEntityId),
    frame: ResolvedPlane,
    (output_mode, direction): (SpatialProjectOutputMode, Option<SpatialProjectDirection>),
    projected_points: Vec<[f64; 3]>,
) -> SpatialSketchProjectedCurve {
    SpatialSketchProjectedCurve {
        id,
        ordinal,
        face: Some(project_face_plane(frame)),
        source_line,
        output_mode,
        direction,
        projected_points,
    }
}

pub(super) fn project_face_plane(f: ResolvedPlane) -> SpatialProjectFacePlane {
    SpatialProjectFacePlane {
        face_index: f.face_index,
        origin: f.origin,
        x_axis: f.u_axis,
        y_axis: f.v_axis,
        normal: f.normal,
    }
}

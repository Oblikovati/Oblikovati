// SPDX-License-Identifier: GPL-2.0-only
//! Multi-body silhouette body/face resolution and direction resolution for `sketch3d.addSurfaceCurve`.

use super::{
    host_context::{
        OutlinePart, SpatialBodyInput, SpatialHostGeometry, SpatialIncludeKind,
        resolve_include_ref, resolve_plane_frame,
    },
    *,
};
use crate::{
    spatial_sketch::{SpatialSilhouetteArc, SpatialSketchRecipe, SpatialSketchSilhouetteCurve},
    tolerances::DIRECTION_TOL,
};

use oblikovati_foundation::FaceKey;

pub(super) fn add_silhouette_curve(
    sketches: &mut DocumentSketches,
    ids: &mut RecipeIdAllocator,
    host: &SpatialHostGeometry,
    request: AddSketch3DSurfaceCurveArgs,
) -> Result<(SpatialSketchRecipe, u64, String), Error> {
    let mut recipe = spatial_at(sketches, request.sketch_index)?.recipe();
    let view_dir = resolve_silhouette_view_dir(&request, host, &recipe)?;
    let bodies = select_silhouette_bodies(host, request.face_refs.as_deref().unwrap_or(&[]))?;
    let computed = compute_body_silhouettes(&bodies, view_dir)?;
    let mut last_id = SketchEntityId(0);
    for (body_name, outline) in computed {
        last_id = push_silhouette_curve(&mut recipe, ids, body_name, view_dir, outline)?;
    }
    Ok((recipe, last_id.0, request.kind))
}

fn resolve_silhouette_view_dir(
    request: &AddSketch3DSurfaceCurveArgs,
    host: &SpatialHostGeometry,
    recipe: &SpatialSketchRecipe,
) -> Result<[f64; 3], Error> {
    if let Some(raw) = request.view_dir.as_deref() {
        return parse_view_dir(raw);
    }
    if let Some(dir_ref) = request.work_refs.as_deref().and_then(|refs| {
        refs.iter()
            .map(String::as_str)
            .find(|s| !s.trim().is_empty())
    }) {
        return resolve_direction_ref(dir_ref, host, recipe);
    }
    Ok([0.0, 0.0, 1.0])
}

fn parse_view_dir(raw: &[f64]) -> Result<[f64; 3], Error> {
    let [x, y, z] = raw else {
        return Err(Error(format!(
            "sketch3d.addSurfaceCurve: expected 3-element viewDir, got len {}",
            raw.len()
        )));
    };
    normalize_dir_vec([*x, *y, *z], "viewDir")
}

pub(super) fn resolve_project_along_vector(
    request: &AddSketch3DSurfaceCurveArgs,
    fallback_normal: [f64; 3],
    host: &SpatialHostGeometry,
    recipe: &SpatialSketchRecipe,
) -> Result<[f64; 3], Error> {
    if let Some(raw) = request.project_direction.as_deref() {
        return parse_view_dir(raw);
    }
    if let Some(dir_ref) = request.work_refs.as_deref().and_then(|refs| {
        refs.iter()
            .map(String::as_str)
            .find(|s| !s.trim().is_empty())
    }) {
        return resolve_direction_ref(dir_ref, host, recipe);
    }
    normalize_dir_vec(fallback_normal, "projectDirection")
}

pub(super) fn resolve_direction_ref(
    reference: &str,
    host: &SpatialHostGeometry,
    recipe: &SpatialSketchRecipe,
) -> Result<[f64; 3], Error> {
    let key = reference.trim();
    if let Ok(plane) = resolve_plane_frame(key, host) {
        return normalize_dir_vec(plane.normal, reference);
    }
    if let Some(SpatialIncludeKind::Segment(a, b)) = resolve_include_ref(key, host) {
        let d = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
        return normalize_dir_vec(d, reference);
    }
    if let Some(dir) = resolve_line_direction(key, recipe) {
        return normalize_dir_vec(dir, reference);
    }
    Err(Error(format!(
        "sketch3d.addSurfaceCurve: silhouette direction ref {reference:?} not found (expected work axis, work plane, planar face, edge, or 3D line)"
    )))
}

fn resolve_line_direction(key: &str, recipe: &SpatialSketchRecipe) -> Option<[f64; 3]> {
    let raw_id = key
        .strip_prefix("line:")
        .or_else(|| key.strip_prefix("entity:"))?;
    let id = SketchEntityId(raw_id.parse::<u64>().ok()?);
    let line = recipe.lines.iter().find(|l| l.id == id)?;
    let p0 = recipe.points.iter().find(|p| p.id == line.endpoints[0])?;
    let p1 = recipe.points.iter().find(|p| p.id == line.endpoints[1])?;
    Some([
        p1.position[0] - p0.position[0],
        p1.position[1] - p0.position[1],
        p1.position[2] - p0.position[2],
    ])
}

fn normalize_dir_vec(v: [f64; 3], reference: &str) -> Result<[f64; 3], Error> {
    let len = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    if !len.is_finite() || len <= DIRECTION_TOL {
        return Err(Error(format!(
            "sketch3d.addSurfaceCurve: direction ref {reference:?} has degenerate vector {v:?} (expected nonzero length)"
        )));
    }
    Ok([v[0] / len, v[1] / len, v[2] / len])
}

type BodySilhouette<'a> = (&'a str, Vec<OutlinePart>);

fn compute_body_silhouettes<'a>(
    bodies: &[&'a SpatialBodyInput],
    view_dir: [f64; 3],
) -> Result<Vec<BodySilhouette<'a>>, Error> {
    bodies
        .iter()
        .map(|body| compute_one_body_silhouette(body, view_dir))
        .collect()
}

fn compute_one_body_silhouette<'a>(
    body: &'a SpatialBodyInput,
    view_dir: [f64; 3],
) -> Result<BodySilhouette<'a>, Error> {
    let refused = |cause: &str| {
        Error(format!(
            "sketch3d.addSurfaceCurve: silhouette on {:?} along {view_dir:?}: {cause}",
            body.name
        ))
    };
    let outline = (body.outline)(view_dir).map_err(|cause| refused(&cause))?;
    if outline.is_empty() {
        return Err(refused(
            "no silhouette edges found, expected a face that turns away",
        ));
    }
    Ok((body.name.as_str(), outline))
}

fn select_silhouette_bodies<'a>(
    host: &'a SpatialHostGeometry,
    face_refs: &[String],
) -> Result<Vec<&'a SpatialBodyInput>, Error> {
    if host.bodies.is_empty() {
        return Err(Error(format!(
            "sketch3d.addSurfaceCurve: silhouette body refs {face_refs:?} unavailable (part has 0 evaluated solid bodies)"
        )));
    }
    let non_empty: Vec<&str> = face_refs
        .iter()
        .map(String::as_str)
        .filter(|s| !s.trim().is_empty())
        .collect();
    if non_empty.is_empty() {
        return Ok(vec![&host.bodies[0]]);
    }
    resolve_silhouette_body_refs(host, &non_empty)
}

fn resolve_silhouette_body_refs<'a>(
    host: &'a SpatialHostGeometry,
    refs: &[&str],
) -> Result<Vec<&'a SpatialBodyInput>, Error> {
    let mut selected_indices = Vec::new();
    let mut selected = Vec::new();
    for target in refs {
        let idx = find_silhouette_body_index(host, target)?;
        if !selected_indices.contains(&idx) {
            selected_indices.push(idx);
            selected.push(&host.bodies[idx]);
        }
    }
    Ok(selected)
}

fn find_silhouette_body_index(host: &SpatialHostGeometry, target: &str) -> Result<usize, Error> {
    let key = target.trim();
    if let Some(idx) = host
        .bodies
        .iter()
        .position(|b| b.name.eq_ignore_ascii_case(key))
    {
        return Ok(idx);
    }
    if let Some(idx) = find_body_by_face_ref(host, key) {
        return Ok(idx);
    }
    Err(Error(format!(
        "sketch3d.addSurfaceCurve: silhouette body ref {target:?} not found (expected one of {} evaluated bodies or a valid face ref)",
        host.bodies.len()
    )))
}

fn find_body_by_face_ref(host: &SpatialHostGeometry, key: &str) -> Option<usize> {
    find_body_by_plane_alias(host, key)
        .or_else(|| {
            host.bodies
                .iter()
                .position(|b| b.faces.iter().any(|f| face_key_matches(f, key)))
        })
        .or_else(|| {
            key.strip_prefix("face:")?
                .parse::<usize>()
                .ok()
                .and_then(|o| find_body_by_face_ordinal(host, o))
        })
}

fn find_body_by_plane_alias(host: &SpatialHostGeometry, key: &str) -> Option<usize> {
    let plane = host
        .planes
        .iter()
        .find(|p| p.aliases.iter().any(|a| a.eq_ignore_ascii_case(key)))?;
    host.bodies
        .iter()
        .position(|b| body_has_any_alias(b, &plane.aliases))
}

fn body_has_any_alias(body: &SpatialBodyInput, aliases: &[String]) -> bool {
    for face in &body.faces {
        if aliases.iter().any(|a| face_key_matches(face, a)) {
            return true;
        }
    }
    false
}

fn face_key_matches(face_key: &[u8], target: &str) -> bool {
    if std::str::from_utf8(face_key).is_ok_and(|s| s.eq_ignore_ascii_case(target)) {
        return true;
    }
    FaceKey::new(face_key.to_vec())
        .ok()
        .is_some_and(|key| key.encode_hex().eq_ignore_ascii_case(target))
}

/// The number of a face counts through the faces of all bodies.
fn find_body_by_face_ordinal(host: &SpatialHostGeometry, target_ord: usize) -> Option<usize> {
    let mut end = 0;
    host.bodies.iter().position(|body| {
        end += body.faces.len();
        target_ord < end
    })
}

fn push_silhouette_curve(
    recipe: &mut SpatialSketchRecipe,
    ids: &mut RecipeIdAllocator,
    body_name: &str,
    view_dir: [f64; 3],
    outline: Vec<OutlinePart>,
) -> Result<SketchEntityId, Error> {
    let (segments, arcs) = straight_and_curved(outline);
    let id = alloc_entity_id(ids)?;
    let ordinal = next_silhouette_ordinal(recipe);
    recipe.silhouette_curves.push(build_silhouette_curve(
        (id, ordinal),
        body_name,
        view_dir,
        (segments, arcs),
    ));
    Ok(id)
}

fn build_silhouette_curve(
    (id, ordinal): (SketchEntityId, u64),
    body_name: &str,
    direction: [f64; 3],
    (segments, arcs): (Vec<[[f64; 3]; 2]>, Vec<SpatialSilhouetteArc>),
) -> SpatialSketchSilhouetteCurve {
    SpatialSketchSilhouetteCurve {
        id,
        ordinal,
        body_name: body_name.to_owned(),
        direction_label: silhouette_direction_label(direction),
        direction,
        exclude_straight_faces: false,
        exclude_internal_faces: false,
        excluded_faces: Vec::new(),
        segments,
        arcs,
        construction: false,
    }
}

fn straight_and_curved(
    outline: Vec<OutlinePart>,
) -> (Vec<[[f64; 3]; 2]>, Vec<SpatialSilhouetteArc>) {
    let (mut segments, mut arcs) = (Vec::new(), Vec::new());
    for (round, path) in outline {
        match <[[f64; 3]; 2]>::try_from(path) {
            Ok(line) => segments.push(line),
            Err(path) => arcs.push(SpatialSilhouetteArc { round, path }),
        }
    }
    (segments, arcs)
}

fn next_silhouette_ordinal(recipe: &SpatialSketchRecipe) -> u64 {
    recipe
        .silhouette_curves
        .iter()
        .map(|c| c.ordinal)
        .max()
        .map_or(1, |m| m + 1)
}

fn silhouette_direction_label(view_dir: [f64; 3]) -> String {
    format!(
        "[{:.3}, {:.3}, {:.3}]",
        view_dir[0], view_dir[1], view_dir[2]
    )
}

pub(super) fn try_offset_circle(
    recipe: &mut SpatialSketchRecipe,
    ids: &mut RecipeIdAllocator,
    src_id: SketchEntityId,
    dist: f64,
) -> Result<Option<SketchEntityId>, Error> {
    let Some(mut circle) = recipe.circles.iter().find(|c| c.id == src_id).copied() else {
        return Ok(None);
    };
    circle.radius = validated_offset_radius(circle.radius, dist)?;
    circle.id = alloc_entity_id(ids)?;
    recipe.circles.push(circle);
    Ok(Some(circle.id))
}

fn validated_offset_radius(radius: f64, dist: f64) -> Result<f64, Error> {
    let next_r = radius + dist;
    if !next_r.is_finite() || next_r <= crate::tolerances::PARAMETRIC_TOL {
        return Err(Error(format!(
            "sketch3d.addSurfaceCurve: offset radius {next_r} from radius {radius} + {dist} must be > 0"
        )));
    }
    Ok(next_r)
}

pub(super) fn try_project_circle(
    recipe: &mut SpatialSketchRecipe,
    ids: &mut RecipeIdAllocator,
    src_id: SketchEntityId,
    frame: super::host_context::ResolvedPlane,
    proj_dir: [f64; 3],
) -> Result<Option<SketchEntityId>, Error> {
    let Some(c) = recipe.circles.iter().find(|c| c.id == src_id).copied() else {
        return Ok(None);
    };
    let cid = alloc_entity_id(ids)?;
    recipe
        .circles
        .push(project_circle_onto_plane(cid, c, frame, proj_dir)?);
    Ok(Some(cid))
}

fn project_circle_onto_plane(
    cid: SketchEntityId,
    c: crate::spatial_sketch::SpatialSketchCircle,
    frame: super::host_context::ResolvedPlane,
    proj_dir: [f64; 3],
) -> Result<crate::spatial_sketch::SpatialSketchCircle, Error> {
    let face = plane_to_project_face(frame);
    crate::spatial_sketch::project_2d_circle_onto_plane(
        cid,
        c.center,
        proj_dir,
        c.radius,
        &face,
        c.construction,
    )
    .map_err(Error)
}

fn plane_to_project_face(
    frame: super::host_context::ResolvedPlane,
) -> crate::spatial_sketch::SpatialProjectFacePlane {
    crate::spatial_sketch::SpatialProjectFacePlane {
        face_index: frame.face_index,
        origin: frame.origin,
        x_axis: frame.u_axis,
        y_axis: frame.v_axis,
        normal: frame.normal,
    }
}

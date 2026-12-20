// SPDX-License-Identifier: GPL-2.0-only
//! Evaluated host body/plane context and plane-frame resolution for `sketch3d.*` wire commands.

use super::*;
use crate::spatial_sketch::{
    SilhouetteFaceInput, SpatialSketchRecipe, SpatialSketchSilhouetteCurve,
    compute_silhouette_segments,
};

/// Evaluated solid body faces passed from the workspace host for 3D silhouette extraction.
#[derive(Clone, Debug, Default)]
pub(super) struct SpatialBodyInput {
    pub name: String,
    pub faces: Vec<SilhouetteFaceInput>,
}

/// Evaluated work plane or planar face frame passed from the workspace host.
#[derive(Clone, Debug, Default)]
pub(super) struct SpatialPlaneInput {
    pub aliases: Vec<String>,
    pub face_index: usize,
    pub origin: [f64; 3],
    pub u_axis: [f64; 3],
    pub v_axis: [f64; 3],
    pub normal: [f64; 3],
}

/// Evaluated 3D point or segment reference (work point/axis or B-rep vertex/edge) for `sketch3d.include`.
#[derive(Clone, Debug)]
pub(super) enum SpatialIncludeKind {
    Point([f64; 3]),
    Segment([f64; 3], [f64; 3]),
}

/// Read-only host context (evaluated solid bodies, datum/face planes, and 3D include refs) for `sketch3d.*`.
#[derive(Clone, Debug, Default)]
pub(super) struct SpatialHostContext {
    pub bodies: Vec<SpatialBodyInput>,
    pub planes: Vec<SpatialPlaneInput>,
    pub(super) includes: Vec<(Vec<String>, SpatialIncludeKind)>,
}

pub(super) type RawFaceEntry = (Vec<u8>, [f64; 3], Vec<[[f64; 3]; 2]>);
pub(super) type RawPlaneEntry = (Vec<String>, usize, [[f64; 3]; 4]);
pub(super) type RawPointEntry = (Vec<String>, [f64; 3]);
pub(super) type RawSegmentEntry = (Vec<String>, [[f64; 3]; 2]);

impl SpatialHostContext {
    pub(super) fn from_slices(
        bodies: &[(String, Vec<RawFaceEntry>)],
        planes: &[RawPlaneEntry],
        points: &[RawPointEntry],
        segments: &[RawSegmentEntry],
    ) -> Self {
        let mut ctx = Self::default();
        for (name, faces) in bodies {
            ctx.add_body(name.clone(), faces.clone());
        }
        for (aliases, face_index, [origin, u_axis, v_axis, normal]) in planes {
            ctx.add_plane(
                aliases.clone(),
                *face_index,
                *origin,
                *u_axis,
                *v_axis,
                *normal,
            );
        }
        ctx.add_include_refs(points, segments);
        ctx
    }

    /// Register evaluated work points and axes/edges as `sketch3d.include` references.
    fn add_include_refs(&mut self, points: &[RawPointEntry], segments: &[RawSegmentEntry]) {
        for (aliases, pos) in points {
            self.includes
                .push((aliases.clone(), SpatialIncludeKind::Point(*pos)));
        }
        for (aliases, [a, b]) in segments {
            self.includes
                .push((aliases.clone(), SpatialIncludeKind::Segment(*a, *b)));
        }
    }

    /// Register one evaluated solid body and its face normals/boundary segments for silhouette queries.
    pub(super) fn add_body(&mut self, name: String, faces: Vec<RawFaceEntry>) {
        let converted = faces
            .into_iter()
            .map(|(key, normal, segments)| SilhouetteFaceInput {
                key,
                normal,
                segments,
            })
            .collect();
        self.bodies.push(SpatialBodyInput {
            name,
            faces: converted,
        });
    }

    /// Register one evaluated work plane or planar model face frame with its reference aliases.
    pub(super) fn add_plane(
        &mut self,
        aliases: Vec<String>,
        face_index: usize,
        origin: [f64; 3],
        u_axis: [f64; 3],
        v_axis: [f64; 3],
        normal: [f64; 3],
    ) {
        self.planes.push(SpatialPlaneInput {
            aliases,
            face_index,
            origin,
            u_axis,
            v_axis,
            normal,
        });
    }
}

/// Resolved 3D plane frame for surface-curve and on-face constraint placement.
#[derive(Clone, Copy)]
pub(super) struct ResolvedPlane {
    pub face_index: usize,
    pub origin: [f64; 3],
    pub u_axis: [f64; 3],
    pub v_axis: [f64; 3],
    pub normal: [f64; 3],
}

pub(super) fn resolve_plane_frame(
    reference: &str,
    host: &SpatialHostContext,
) -> Result<ResolvedPlane, Error> {
    let key = reference.trim();
    if let Some(origin_plane) = resolve_origin_plane(key) {
        return Ok(origin_plane);
    }
    if let Some(plane) = host
        .planes
        .iter()
        .find(|p| p.aliases.iter().any(|a| a.eq_ignore_ascii_case(key)))
    {
        return Ok(ResolvedPlane {
            face_index: plane.face_index,
            origin: plane.origin,
            u_axis: plane.u_axis,
            v_axis: plane.v_axis,
            normal: plane.normal,
        });
    }
    Err(Error(format!(
        "sketch3d.addSurfaceCurve: unknown plane or face ref {reference:?} (expected xy|xz|yz, origin/plane/<xy|xz|yz>, or an existing work plane/face ref)"
    )))
}

fn resolve_origin_plane(reference: &str) -> Option<ResolvedPlane> {
    let (u_axis, v_axis, normal) = match reference.to_ascii_lowercase().as_str() {
        "xy" | "xy plane" | "origin/plane/xy" => {
            ([1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0])
        }
        "yz" | "yz plane" | "origin/plane/yz" => {
            ([0.0, 1.0, 0.0], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0])
        }
        "xz" | "xz plane" | "origin/plane/xz" => {
            ([1.0, 0.0, 0.0], [0.0, 0.0, 1.0], [0.0, 1.0, 0.0])
        }
        _ => return None,
    };
    Some(ResolvedPlane {
        face_index: 0,
        origin: [0.0; 3],
        u_axis,
        v_axis,
        normal,
    })
}

pub(super) fn add_silhouette_curve(
    sketches: &mut DocumentSketches,
    ids: &mut RecipeIdAllocator,
    host: &SpatialHostContext,
    view_dir: [f64; 3],
    request: AddSketch3DSurfaceCurveArgs,
) -> Result<(SpatialSketchRecipe, u64, String), Error> {
    let body = select_silhouette_body(host, request.face_refs.as_deref().unwrap_or(&[]))?;
    let segments =
        compute_silhouette_segments(&body.faces, view_dir, false, false, &[]).map_err(|e| {
            Error(format!(
                "sketch3d.addSurfaceCurve: silhouette on {:?}: {e}",
                body.name
            ))
        })?;
    let mut recipe = spatial_at(sketches, request.sketch_index)?.recipe();
    let cid = push_silhouette_curve(&mut recipe, ids, &body.name, view_dir, segments)?;
    Ok((recipe, cid.0, request.kind))
}

fn select_silhouette_body<'a>(
    host: &'a SpatialHostContext,
    face_refs: &[String],
) -> Result<&'a SpatialBodyInput, Error> {
    if host.bodies.is_empty() {
        return Err(Error(format!(
            "sketch3d.addSurfaceCurve: silhouette body refs {face_refs:?} unavailable (part has 0 evaluated solid bodies)"
        )));
    }
    let non_empty: Vec<&str> = face_refs
        .iter()
        .map(String::as_str)
        .filter(|s| !s.is_empty())
        .collect();
    if non_empty.is_empty() {
        return Ok(&host.bodies[0]);
    }
    resolve_silhouette_body_refs(host, &non_empty)
}

fn resolve_silhouette_body_refs<'a>(
    host: &'a SpatialHostContext,
    refs: &[&str],
) -> Result<&'a SpatialBodyInput, Error> {
    let mut matched: Option<&'a SpatialBodyInput> = None;
    for target in refs {
        let body = find_silhouette_body(host, target)?;
        if matched.is_none() || !target.starts_with("face:") {
            matched = Some(body);
        }
    }
    Ok(matched.unwrap_or(&host.bodies[0]))
}

fn find_silhouette_body<'a>(
    host: &'a SpatialHostContext,
    target: &str,
) -> Result<&'a SpatialBodyInput, Error> {
    host.bodies
        .iter()
        .find(|b| b.name.eq_ignore_ascii_case(target))
        .or_else(|| host.bodies.first().filter(|_| target.starts_with("face:")))
        .ok_or_else(|| {
            Error(format!(
                "sketch3d.addSurfaceCurve: silhouette body ref {target:?} not found (expected one of {} evaluated bodies)",
                host.bodies.len()
            ))
        })
}

fn push_silhouette_curve(
    recipe: &mut SpatialSketchRecipe,
    ids: &mut RecipeIdAllocator,
    body_name: &str,
    view_dir: [f64; 3],
    segments: Vec<[[f64; 3]; 2]>,
) -> Result<SketchEntityId, Error> {
    let cid = alloc_entity_id(ids)?;
    let ordinal = next_silhouette_ordinal(recipe);
    recipe.silhouette_curves.push(SpatialSketchSilhouetteCurve {
        id: cid,
        ordinal,
        body_name: body_name.to_owned(),
        direction_label: silhouette_direction_label(view_dir),
        direction: view_dir,
        exclude_straight_faces: false,
        exclude_internal_faces: false,
        excluded_faces: Vec::new(),
        segments,
        construction: false,
    });
    Ok(cid)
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

/// Resolve a `sketch3d.include` reference: origin point/axes, else an alias the host minted
/// for a work point/axis or body edge/vertex. Ordinals are never re-parsed here, so a ref
/// resolves to exactly the entity the host named.
pub(super) fn resolve_include_ref(
    reference: &str,
    host: &SpatialHostContext,
) -> Option<SpatialIncludeKind> {
    let key = reference.trim();
    if let Some(origin) = resolve_origin_include_ref(key) {
        return Some(origin);
    }
    host.includes
        .iter()
        .find(|(aliases, _)| aliases.iter().any(|a| a.eq_ignore_ascii_case(key)))
        .map(|(_, kind)| kind.clone())
}

fn resolve_origin_include_ref(reference: &str) -> Option<SpatialIncludeKind> {
    match reference.to_ascii_lowercase().as_str() {
        "origin/point/center" | "center point" => Some(SpatialIncludeKind::Point([0.0; 3])),
        "origin/axis/x" | "x axis" => Some(SpatialIncludeKind::Segment([0.0; 3], [1.0, 0.0, 0.0])),
        "origin/axis/y" | "y axis" => Some(SpatialIncludeKind::Segment([0.0; 3], [0.0, 1.0, 0.0])),
        "origin/axis/z" | "z axis" => Some(SpatialIncludeKind::Segment([0.0; 3], [0.0, 0.0, 1.0])),
        _ => None,
    }
}

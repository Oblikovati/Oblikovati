// SPDX-License-Identifier: GPL-2.0-only
//! Evaluated host body/plane context and plane-frame resolution for `sketch3d.*` wire commands.

use super::*;
use crate::spatial_sketch::{
    SilhouetteFaceInput, SpatialSketchRecipe, SpatialSketchSilhouetteCurve,
    compute_silhouette_segments,
};

/// Evaluated solid body faces passed from the workspace host for 3D silhouette extraction.
#[derive(Clone, Debug, Default)]
pub struct SpatialBodyInput {
    pub name: String,
    pub faces: Vec<SilhouetteFaceInput>,
}

/// Evaluated work plane or planar face frame passed from the workspace host.
#[derive(Clone, Debug, Default)]
pub struct SpatialPlaneInput {
    pub aliases: Vec<String>,
    pub face_index: usize,
    pub origin: [f64; 3],
    pub u_axis: [f64; 3],
    pub v_axis: [f64; 3],
    pub normal: [f64; 3],
}

/// Read-only host context (evaluated solid bodies and datum/face planes) for `sketch3d.*` commands.
#[derive(Clone, Debug, Default)]
pub struct SpatialHostContext {
    pub bodies: Vec<SpatialBodyInput>,
    pub planes: Vec<SpatialPlaneInput>,
}

pub(super) type RawFaceEntry = (Vec<u8>, [f64; 3], Vec<[[f64; 3]; 2]>);
pub(super) type RawPlaneEntry = (Vec<String>, usize, [[f64; 3]; 4]);

impl SpatialHostContext {
    pub(super) fn from_slices(
        bodies: &[(String, Vec<RawFaceEntry>)],
        planes: &[RawPlaneEntry],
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
        ctx
    }

    /// Register one evaluated solid body and its face normals/boundary segments for silhouette queries.
    ///
    /// # Example
    /// ```no_run
    /// let mut ctx = oblikovati_sketch::SpatialHostContext::default();
    /// ctx.add_body("Solid1".into(), vec![]);
    /// ```
    pub fn add_body(&mut self, name: String, faces: Vec<RawFaceEntry>) {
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
    ///
    /// # Example
    /// ```no_run
    /// let mut ctx = oblikovati_sketch::SpatialHostContext::default();
    /// ctx.add_plane(vec!["Work Plane1".into()], 0, [0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]);
    /// ```
    pub fn add_plane(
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
    let target = face_refs.first().map(String::as_str).unwrap_or("");
    if host.bodies.is_empty() {
        return Err(Error(format!(
            "sketch3d.addSurfaceCurve: silhouette body ref {target:?} unavailable (part has 0 evaluated solid bodies)"
        )));
    }
    if target.is_empty() {
        return Ok(&host.bodies[0]);
    }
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
    let ordinal = recipe
        .silhouette_curves
        .iter()
        .map(|c| c.ordinal)
        .max()
        .map_or(1, |m| m + 1);
    let dir_label = format!(
        "[{:.3}, {:.3}, {:.3}]",
        view_dir[0], view_dir[1], view_dir[2]
    );
    recipe.silhouette_curves.push(SpatialSketchSilhouetteCurve {
        id: cid,
        ordinal,
        body_name: body_name.to_owned(),
        direction_label: dir_label,
        direction: view_dir,
        exclude_straight_faces: false,
        exclude_internal_faces: false,
        excluded_faces: Vec::new(),
        segments,
        construction: false,
    });
    Ok(cid)
}

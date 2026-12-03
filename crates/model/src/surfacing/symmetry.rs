// SPDX-License-Identifier: GPL-2.0-only
//! Layer & body symmetry planes, mirrored B-Rep evaluation, and centerline G0/G1/G2 enforcement (#4249).

use super::{
    ContinuityOrder, ObjectPivot,
    transform::{SurfacingTransform, transform_brep_body},
};
use crate::feature::non_parametric_base::{BrepBodyModel, BsplinePoint3, BsplineSurfaceModel};
use crate::vec3;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

const PLANE_EPS: f64 = 1e-12;

/// Planar symmetry specification (`origin` in database units `cm` + unit `normal`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SymmetryPlane {
    pub origin: [f64; 3],
    pub normal: [f64; 3],
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

impl Default for SymmetryPlane {
    /// Default Alias/Oblikovati symmetry plane: world XZ (`y = 0`, normal `+Y`).
    fn default() -> Self {
        Self::world_xz()
    }
}

impl SymmetryPlane {
    /// Create a validated symmetry plane from `origin` (cm) and non-zero `normal`.
    /// Example: `SymmetryPlane::new([0.,0.,0.], [0.,2.,0.])?`.
    pub fn new(origin: [f64; 3], normal: [f64; 3]) -> Result<Self, String> {
        if origin.iter().any(|c| !c.is_finite()) {
            return Err(format!(
                "symmetry plane origin {origin:?}: expected finite coordinates"
            ));
        }
        if normal.iter().any(|c| !c.is_finite()) {
            return Err(format!(
                "symmetry plane normal {normal:?}: expected finite coordinates"
            ));
        }
        let unit = vec3::normalize(normal, PLANE_EPS)
            .ok_or_else(|| format!("symmetry plane normal {normal:?}: must be non-zero"))?;
        Ok(Self {
            origin,
            normal: unit,
            name: None,
        })
    }

    /// Attach a human-readable plane label (e.g. `"XZ plane (Alias default)"`).
    pub fn with_name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// World XZ plane (`y = 0`, normal `[0, 1, 0]`, matching `half-hood.symmetry.json`).
    pub fn world_xz() -> Self {
        Self {
            origin: [0.0, 0.0, 0.0],
            normal: [0.0, 1.0, 0.0],
            name: Some("XZ plane".into()),
        }
    }

    /// World YZ plane (`x = 0`, normal `[1, 0, 0]`).
    pub fn world_yz() -> Self {
        Self {
            origin: [0.0, 0.0, 0.0],
            normal: [1.0, 0.0, 0.0],
            name: Some("YZ plane".into()),
        }
    }

    /// World XY plane (`z = 0`, normal `[0, 0, 1]`).
    pub fn world_xy() -> Self {
        Self {
            origin: [0.0, 0.0, 0.0],
            normal: [0.0, 0.0, 1.0],
            name: Some("XY plane".into()),
        }
    }

    /// Signed distance from `point` to this plane along `self.normal`.
    pub fn signed_distance(&self, point: [f64; 3]) -> f64 {
        vec3::dot(vec3::sub(point, self.origin), self.normal)
    }

    /// Orthogonal projection of `point` onto this symmetry plane.
    pub fn project_point(&self, point: [f64; 3]) -> [f64; 3] {
        let d = self.signed_distance(point);
        vec3::sub(point, vec3::scale(self.normal, d))
    }

    /// Reflect `point` across this symmetry plane.
    pub fn mirror_point(&self, point: [f64; 3]) -> [f64; 3] {
        let d = self.signed_distance(point);
        vec3::sub(point, vec3::scale(self.normal, 2.0 * d))
    }

    /// Reflect a free direction vector across this symmetry plane.
    pub fn mirror_vector(&self, vector: [f64; 3]) -> [f64; 3] {
        let d = vec3::dot(vector, self.normal);
        vec3::sub(vector, vec3::scale(self.normal, 2.0 * d))
    }

    /// Convert this plane into a `SurfacingTransform::MirrorPlane`.
    pub fn to_transform(&self) -> SurfacingTransform {
        SurfacingTransform::MirrorPlane {
            origin: self.origin,
            normal: self.normal,
        }
    }
}

/// Per-layer and per-body symmetry modeling state (`SYMMETRY-PLANE.md`, `half-hood.symmetry.json`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SymmetryLayerState {
    pub layer_name: String,
    pub enabled: bool,
    #[serde(default)]
    pub display_suspended: bool,
    pub plane: SymmetryPlane,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub body_overrides: BTreeMap<String, bool>,
}

impl SymmetryLayerState {
    /// Create a layer symmetry state (defaults to symmetry off unless enabled explicitly).
    /// Example: `SymmetryLayerState::new("DefaultLayer", SymmetryPlane::world_xz())`.
    pub fn new(layer_name: impl Into<String>, plane: SymmetryPlane) -> Self {
        Self {
            layer_name: layer_name.into(),
            enabled: false,
            display_suspended: false,
            plane,
            body_overrides: BTreeMap::new(),
        }
    }

    /// Toggle layer-wide symmetry on or off (`Layers > Symmetry > On / Off`).
    pub fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
    }

    /// Suspend or resume ghost display without modifying the symmetry plane or enabled flag.
    pub fn set_display_suspended(&mut self, suspended: bool) {
        self.display_suspended = suspended;
    }

    /// Update this layer's symmetry plane (`Set Symmetry Plane`).
    pub fn set_plane(&mut self, plane: SymmetryPlane) {
        self.plane = plane;
    }

    /// Copy the symmetry plane from another layer without altering `enabled`.
    pub fn copy_plane_from(&mut self, other: &Self) {
        self.plane = other.plane.clone();
    }

    /// Set a per-body symmetry override on this layer.
    pub fn set_body_symmetry(&mut self, body_id: impl Into<String>, enabled: bool) {
        self.body_overrides.insert(body_id.into(), enabled);
    }

    /// Return whether `body_id` has active symmetry (per-body override or layer default).
    pub fn is_body_symmetric(&self, body_id: &str) -> bool {
        self.body_overrides
            .get(body_id)
            .copied()
            .unwrap_or(self.enabled)
    }

    /// Return whether a live dashed ghost mirror should be displayed for `body_id`.
    pub fn shows_ghost_for_body(&self, body_id: &str) -> bool {
        !self.display_suspended && self.is_body_symmetric(body_id)
    }

    /// Standard name for realized symmetric geometry (`Create Symmetric Geometry` -> `<name>_symmetric`).
    pub fn symmetric_object_name(original_name: &str) -> String {
        format!("{original_name}_symmetric")
    }
}

/// Natural parametric boundary edge of a NURBS surface patch.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SurfaceBoundaryEdge {
    UMin,
    UMax,
    VMin,
    VMax,
}

/// Evaluate the mirrored `BrepBodyModel` across `plane`, reversing surface U-parameterization so normals stay valid.
/// Example: `mirror_brep_body_across_plane(&body, &SymmetryPlane::world_xz())?`.
pub fn mirror_brep_body_across_plane(
    body: &BrepBodyModel,
    plane: &SymmetryPlane,
) -> Result<BrepBodyModel, String> {
    let validated = SymmetryPlane::new(plane.origin, plane.normal)?;
    transform_brep_body(body, &ObjectPivot::default(), validated.to_transform())
}

/// Snap and align centerline CVs of a NURBS surface boundary to satisfy G0, G1, or G2 continuity across `plane`.
/// Example: `enforce_symmetry_plane_continuity(&body, 0, SurfaceBoundaryEdge::VMin, &plane, ContinuityOrder::G1Tangent)?`.
pub fn enforce_symmetry_plane_continuity(
    body: &BrepBodyModel,
    face_index: usize,
    boundary: SurfaceBoundaryEdge,
    plane: &SymmetryPlane,
    order: ContinuityOrder,
) -> Result<BrepBodyModel, String> {
    let validated = SymmetryPlane::new(plane.origin, plane.normal)?;
    let mut out = body.clone();
    let face_count = out.faces.len();
    let face = out
        .faces
        .get_mut(face_index)
        .ok_or_else(|| format!("face index {face_index}: out of bounds for {face_count} faces"))?;
    let kind = face.surface.kind.clone();
    let surf = face
        .surface
        .bspline
        .as_mut()
        .ok_or_else(|| format!("face {face_index}: expected bspline surface, got {kind:?}"))?;
    enforce_surface_boundary_continuity(surf, boundary, &validated, order)?;
    Ok(out)
}

fn enforce_surface_boundary_continuity(
    surf: &mut BsplineSurfaceModel,
    boundary: SurfaceBoundaryEdge,
    plane: &SymmetryPlane,
    order: ContinuityOrder,
) -> Result<(), String> {
    if matches!(order, ContinuityOrder::FreeBoundary) {
        return Ok(());
    }
    if surf.poles_u < 2 || surf.poles_v < 2 {
        return Err(format!(
            "surface poles ({}, {}): expected >= 2x2",
            surf.poles_u, surf.poles_v
        ));
    }
    let (pu, pv) = (surf.poles_u as usize, surf.poles_v as usize);
    if surf.poles.len() != pu.saturating_mul(pv) {
        return Err(format!(
            "surface pole count {}: expected {}",
            surf.poles.len(),
            pu * pv
        ));
    }
    let (along_count, cross_count, g2_ratio) = match boundary {
        SurfaceBoundaryEdge::UMin => (
            pv,
            pu,
            g2_distance_ratio(&surf.knots_u, surf.degree_u, false),
        ),
        SurfaceBoundaryEdge::UMax => (
            pv,
            pu,
            g2_distance_ratio(&surf.knots_u, surf.degree_u, true),
        ),
        SurfaceBoundaryEdge::VMin => (
            pu,
            pv,
            g2_distance_ratio(&surf.knots_v, surf.degree_v, false),
        ),
        SurfaceBoundaryEdge::VMax => (
            pu,
            pv,
            g2_distance_ratio(&surf.knots_v, surf.degree_v, true),
        ),
    };
    let needs_g1 = matches!(
        order,
        ContinuityOrder::G1Tangent
            | ContinuityOrder::ImpliedTangent
            | ContinuityOrder::G2Curvature
            | ContinuityOrder::ImpliedCurvature
            | ContinuityOrder::G3CurvatureRate
    );
    let needs_g2 = matches!(
        order,
        ContinuityOrder::G2Curvature
            | ContinuityOrder::ImpliedCurvature
            | ContinuityOrder::G3CurvatureRate
    );
    if needs_g2 && cross_count < 3 {
        return Err(format!(
            "symmetry G2 continuity requires >= 3 cross-boundary CVs, got {cross_count}"
        ));
    }
    for along in 0..along_count {
        let i0 = boundary_pole_index(boundary, pu, pv, along, 0);
        let p0 = plane.project_point(to_arr(surf.poles[i0]));
        surf.poles[i0] = from_arr(p0);
        if !needs_g1 {
            continue;
        }
        let i1 = boundary_pole_index(boundary, pu, pv, along, 1);
        let d1 = plane.signed_distance(to_arr(surf.poles[i1]));
        let p1 = vec3::add(p0, vec3::scale(plane.normal, d1));
        surf.poles[i1] = from_arr(p1);
        if !needs_g2 || d1.abs() <= PLANE_EPS {
            continue;
        }
        let i2 = boundary_pole_index(boundary, pu, pv, along, 2);
        let p2_proj = plane.project_point(to_arr(surf.poles[i2]));
        let d2 = d1 * g2_ratio;
        surf.poles[i2] = from_arr(vec3::add(p2_proj, vec3::scale(plane.normal, d2)));
    }
    Ok(())
}

fn boundary_pole_index(
    boundary: SurfaceBoundaryEdge,
    pu: usize,
    pv: usize,
    along: usize,
    depth: usize,
) -> usize {
    match boundary {
        SurfaceBoundaryEdge::UMin => depth * pv + along,
        SurfaceBoundaryEdge::UMax => (pu - 1 - depth) * pv + along,
        SurfaceBoundaryEdge::VMin => along * pv + depth,
        SurfaceBoundaryEdge::VMax => along * pv + (pv - 1 - depth),
    }
}

/// Exact clamped B-spline normal-distance ratio `d2 / d1` that zeros `d^2S/dt^2 · n` at the boundary.
fn g2_distance_ratio(knots: &[f64], degree: i32, from_end: bool) -> f64 {
    let p = degree.max(1) as usize;
    if knots.len() < p + 3 {
        return 2.0;
    }
    let (span1, span2) = if !from_end {
        (knots[p + 1] - knots[p], knots[p + 2] - knots[p])
    } else {
        let last = knots.len() - 1;
        (
            knots[last - p] - knots[last - p - 1],
            knots[last - p] - knots[last - p - 2],
        )
    };
    if span1.abs() > PLANE_EPS && span2.is_finite() {
        1.0 + (span2 / span1).abs()
    } else {
        2.0
    }
}

fn to_arr(p: BsplinePoint3) -> [f64; 3] {
    [p.x, p.y, p.z]
}

fn from_arr(a: [f64; 3]) -> BsplinePoint3 {
    BsplinePoint3 {
        x: a[0],
        y: a[1],
        z: a[2],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::feature::non_parametric_base::{BrepFaceModel, BrepSurfaceModel};

    fn half_hood_patch() -> BrepBodyModel {
        let mut poles = Vec::with_capacity(16);
        for iu in 0..4 {
            let x = iu as f64 * 3.0;
            // Slightly off-plane centerline at v=0, tilted tangent at v=1, arbitrary v=2, v=3.
            poles.push(from_arr([x, 0.05, 1.0]));
            poles.push(from_arr([x + 0.4, 1.5, 1.3]));
            poles.push(from_arr([x + 0.2, 4.0, 0.9]));
            poles.push(from_arr([x, 6.0, 0.0]));
        }
        BrepBodyModel {
            faces: vec![BrepFaceModel {
                surface: BrepSurfaceModel {
                    kind: "bspline".into(),
                    bspline: Some(BsplineSurfaceModel {
                        degree_u: 3,
                        degree_v: 3,
                        poles_u: 4,
                        poles_v: 4,
                        poles,
                        weights: None,
                        knots_u: vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0],
                        knots_v: vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0],
                        periodic_u: false,
                        periodic_v: false,
                    }),
                    ..Default::default()
                },
                ..Default::default()
            }],
            ..Default::default()
        }
    }

    #[test]
    fn symmetry_layer_state_and_plane_defaults_match_spec() {
        let plane = SymmetryPlane::default();
        assert_eq!(plane.origin, [0.0, 0.0, 0.0]);
        assert_eq!(plane.normal, [0.0, 1.0, 0.0]);
        assert_eq!(plane.mirror_point([3.0, 2.5, 1.0]), [3.0, -2.5, 1.0]);

        let mut layer = SymmetryLayerState::new("DefaultLayer", plane);
        assert!(!layer.shows_ghost_for_body("hood"));
        layer.set_enabled(true);
        assert!(layer.shows_ghost_for_body("hood"));
        layer.set_body_symmetry("trim", false);
        assert!(!layer.is_body_symmetric("trim"));
        layer.set_display_suspended(true);
        assert!(!layer.shows_ghost_for_body("hood"));
        assert_eq!(
            SymmetryLayerState::symmetric_object_name("blend#2"),
            "blend#2_symmetric"
        );
    }

    #[test]
    fn enforce_g0_g1_g2_aligns_centerline_and_derivatives() {
        let body = half_hood_patch();
        let plane = SymmetryPlane::world_xz();

        let g0 = enforce_symmetry_plane_continuity(
            &body,
            0,
            SurfaceBoundaryEdge::VMin,
            &plane,
            ContinuityOrder::G0Position,
        )
        .unwrap();
        let s0 = g0.faces[0].surface.bspline.as_ref().unwrap();
        for u in 0..4 {
            assert!(plane.signed_distance(to_arr(s0.poles[u * 4])).abs() < 1e-12);
        }

        let g2 = enforce_symmetry_plane_continuity(
            &body,
            0,
            SurfaceBoundaryEdge::VMin,
            &plane,
            ContinuityOrder::G2Curvature,
        )
        .unwrap();
        let s2 = g2.faces[0].surface.bspline.as_ref().unwrap();
        for u in 0..4 {
            let p0 = to_arr(s2.poles[u * 4]);
            let p1 = to_arr(s2.poles[u * 4 + 1]);
            let p2 = to_arr(s2.poles[u * 4 + 2]);
            // G0: p0 on y=0
            assert!(p0[1].abs() < 1e-12);
            // G1: p1 - p0 parallel to +Y normal (same X and Z as p0)
            assert!((p1[0] - p0[0]).abs() < 1e-12);
            assert!((p1[2] - p0[2]).abs() < 1e-12);
            // G2 (single-span cubic Bezier -> ratio 2.0): y(p2) == 2 * y(p1)
            assert!((p2[1] - 2.0 * p1[1]).abs() < 1e-12);
        }
    }

    #[test]
    fn mirror_brep_body_across_plane_reflects_bounds() {
        let body = half_hood_patch();
        let plane = SymmetryPlane::world_xz();
        let mirrored = mirror_brep_body_across_plane(&body, &plane).unwrap();
        let surf = mirrored.faces[0].surface.bspline.as_ref().unwrap();
        assert!(surf.poles.iter().all(|p| p.y <= 0.0));
    }
}

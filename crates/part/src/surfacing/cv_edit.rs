// SPDX-License-Identifier: GPL-2.0-only
//! Direct NURBS control-vertex (CV), hull, proportional-falloff, and rational-weight edits (#4249).

use super::cv_frame::{
    curve_cv_world_delta, surface_cv_world_delta, surface_dims, surface_pole_index, to_arr,
};
use crate::feature::non_parametric_base::{
    BrepBodyModel, BsplineCurveModel, BsplinePoint3, BsplineSurfaceModel,
};
use crate::vec3;
use serde::{Deserialize, Serialize};
use std::f64::consts::PI;

const MIN_WEIGHT: f64 = 1e-12;
const VERTEX_SNAP_EPS: f64 = 1e-9;

/// Coordinate frame used to interpret a CV or hull displacement vector (`transform-cv`, `move-cv-normal`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum CvMoveMode {
    /// World XYZ displacement `[dx, dy, dz]` in database units (cm).
    #[default]
    Xyz,
    /// Local surface/curve frame `[dn, du, dv]` along normal, U-tangent, and V-tangent.
    Nuv,
    /// Slide along the local control-hull legs `[du_slide, dv_slide, _]` (in cm).
    Slide,
}

/// Falloff curve for proportional CV modification (`cv-proportional-modification`, `soft-proportional-modification`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ProportionalFalloff {
    #[default]
    Linear,
    Smooth,
    Bell,
}

impl ProportionalFalloff {
    /// Evaluate normalized influence weight in `[0.0, 1.0]` at Euclidean `distance` within `radius`.
    /// Example: `ProportionalFalloff::Linear.weight(2.5, 5.0) == 0.5`.
    pub fn weight(self, distance: f64, radius: f64) -> f64 {
        if !distance.is_finite() || !radius.is_finite() || radius <= 0.0 {
            return if distance == 0.0 { 1.0 } else { 0.0 };
        }
        if distance <= 0.0 {
            return 1.0;
        }
        if distance >= radius {
            return 0.0;
        }
        let t = (distance / radius).clamp(0.0, 1.0);
        let s = 1.0 - t;
        match self {
            Self::Linear => s,
            Self::Smooth => s * s * (3.0 - 2.0 * s),
            Self::Bell => 0.5 * (1.0 + (PI * t).cos()),
        }
    }
}

/// Optional proportional-edit radius (cm) and falloff shape.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProportionalFalloffConfig {
    pub radius: f64,
    pub falloff: ProportionalFalloff,
}

/// Target CV addressed by a rational-weight edit.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum CvWeightTarget {
    SurfaceCv {
        face_index: usize,
        u_index: usize,
        v_index: usize,
    },
    CurveCv {
        edge_index: usize,
        cv_index: usize,
    },
}

/// Rational NURBS control-vertex weight edit (`w > 0`).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CvWeightEdit {
    pub target: CvWeightTarget,
    pub weight: f64,
}

impl CvWeightEdit {
    /// Apply this weight edit non-destructively to `body`, promoting non-rational weights to `1.0` if needed.
    /// Example: `CvWeightEdit { target: CvWeightTarget::CurveCv { edge_index: 0, cv_index: 1 }, weight: 2.0 }.apply(&body)?`.
    pub fn apply(self, body: &BrepBodyModel) -> Result<BrepBodyModel, String> {
        if !self.weight.is_finite() || self.weight < MIN_WEIGHT {
            return Err(format!(
                "cv weight {}: expected finite weight >= {MIN_WEIGHT}",
                self.weight
            ));
        }
        let mut out = body.clone();
        match self.target {
            CvWeightTarget::SurfaceCv {
                face_index,
                u_index,
                v_index,
            } => {
                let surf = surface_mut(&mut out, face_index)?;
                let idx = surface_pole_index(surf, u_index, v_index)?;
                let weights = surf
                    .weights
                    .get_or_insert_with(|| vec![1.0; surf.poles.len()]);
                if weights.len() != surf.poles.len() {
                    return Err(format!(
                        "surface weights length {}: expected {}",
                        weights.len(),
                        surf.poles.len()
                    ));
                }
                weights[idx] = self.weight;
            }
            CvWeightTarget::CurveCv {
                edge_index,
                cv_index,
            } => {
                let curve = curve_mut(&mut out, edge_index)?;
                if cv_index >= curve.poles.len() {
                    return Err(format!(
                        "curve CV index {cv_index}: out of bounds for {} poles",
                        curve.poles.len()
                    ));
                }
                let weights = curve
                    .weights
                    .get_or_insert_with(|| vec![1.0; curve.poles.len()]);
                if weights.len() != curve.poles.len() {
                    return Err(format!(
                        "curve weights length {}: expected {}",
                        weights.len(),
                        curve.poles.len()
                    ));
                }
                weights[cv_index] = self.weight;
            }
        }
        Ok(out)
    }
}

/// Move a single NURBS surface control vertex (with optional proportional falloff) without mutating `body`.
/// Example: `move_surface_cv(&body, 0, 1, 1, CvMoveMode::Nuv, [0.5, 0.0, 0.0], None)?`.
pub fn move_surface_cv(
    body: &BrepBodyModel,
    face_index: usize,
    u_index: usize,
    v_index: usize,
    mode: CvMoveMode,
    delta: [f64; 3],
    proportional: Option<ProportionalFalloffConfig>,
) -> Result<BrepBodyModel, String> {
    validate_delta(delta, "move_surface_cv")?;
    validate_proportional(proportional)?;
    let mut out = body.clone();
    let surf = surface_mut(&mut out, face_index)?;
    let primary = surface_pole_index(surf, u_index, v_index)?;
    let world_delta = surface_cv_world_delta(surf, u_index, v_index, mode, delta)?;
    let anchor = to_arr(surf.poles[primary]);
    apply_weighted_deltas(
        &mut surf.poles,
        &[anchor],
        &[primary],
        world_delta,
        proportional,
    );
    Ok(out)
}

/// Move a single 3D NURBS curve control vertex (with optional proportional falloff) without mutating `body`.
/// Example: `move_curve_cv(&body, 0, 1, CvMoveMode::Xyz, [0.0, 1.0, 0.0], None)?`.
pub fn move_curve_cv(
    body: &BrepBodyModel,
    edge_index: usize,
    cv_index: usize,
    mode: CvMoveMode,
    delta: [f64; 3],
    proportional: Option<ProportionalFalloffConfig>,
) -> Result<BrepBodyModel, String> {
    validate_delta(delta, "move_curve_cv")?;
    validate_proportional(proportional)?;
    let mut out = body.clone();
    let (start_v, end_v, old_start, old_end, new_start, new_end) = {
        let edge = out
            .edges
            .get_mut(edge_index)
            .ok_or_else(|| format!("edge index {edge_index}: out of bounds"))?;
        let curve = edge.curve.bspline.as_mut().ok_or_else(|| {
            format!(
                "edge {edge_index}: expected bspline curve, got {:?}",
                edge.curve.kind
            )
        })?;
        if cv_index >= curve.poles.len() {
            return Err(format!(
                "curve CV index {cv_index}: out of bounds for {} poles",
                curve.poles.len()
            ));
        }
        let old_start = to_arr(curve.poles[0]);
        let old_end = to_arr(curve.poles[curve.poles.len() - 1]);
        let world_delta = curve_cv_world_delta(curve, cv_index, mode, delta)?;
        let anchor = to_arr(curve.poles[cv_index]);
        apply_weighted_deltas(
            &mut curve.poles,
            &[anchor],
            &[cv_index],
            world_delta,
            proportional,
        );
        let new_start = to_arr(curve.poles[0]);
        let new_end = to_arr(curve.poles[curve.poles.len() - 1]);
        (
            edge.start_vertex,
            edge.end_vertex,
            old_start,
            old_end,
            new_start,
            new_end,
        )
    };
    sync_endpoint_vertex(&mut out, start_v, old_start, new_start);
    sync_endpoint_vertex(&mut out, end_v, old_end, new_end);
    Ok(out)
}

/// Move an entire U-row (`u = u_row`, all V) of a NURBS surface control hull.
/// Example: `move_hull_row(&body, 0, 1, CvMoveMode::Xyz, [0.0, 0.0, 0.5], None)?`.
pub fn move_hull_row(
    body: &BrepBodyModel,
    face_index: usize,
    u_row: usize,
    mode: CvMoveMode,
    delta: [f64; 3],
    proportional: Option<ProportionalFalloffConfig>,
) -> Result<BrepBodyModel, String> {
    validate_delta(delta, "move_hull_row")?;
    validate_proportional(proportional)?;
    let mut out = body.clone();
    let surf = surface_mut(&mut out, face_index)?;
    let (pu, pv) = surface_dims(surf)?;
    if u_row >= pu {
        return Err(format!("hull row u={u_row}: out of bounds for polesU={pu}"));
    }
    let primary: Vec<usize> = (0..pv).map(|v| u_row * pv + v).collect();
    let anchors: Vec<[f64; 3]> = primary.iter().map(|&i| to_arr(surf.poles[i])).collect();
    let mid_v = pv / 2;
    let world_delta = surface_cv_world_delta(surf, u_row, mid_v, mode, delta)?;
    apply_weighted_deltas(
        &mut surf.poles,
        &anchors,
        &primary,
        world_delta,
        proportional,
    );
    Ok(out)
}

/// Move an entire V-column (`v = v_col`, all U) of a NURBS surface control hull.
/// Example: `move_hull_column(&body, 0, 2, CvMoveMode::Xyz, [0.0, 0.0, 0.5], None)?`.
pub fn move_hull_column(
    body: &BrepBodyModel,
    face_index: usize,
    v_col: usize,
    mode: CvMoveMode,
    delta: [f64; 3],
    proportional: Option<ProportionalFalloffConfig>,
) -> Result<BrepBodyModel, String> {
    validate_delta(delta, "move_hull_column")?;
    validate_proportional(proportional)?;
    let mut out = body.clone();
    let surf = surface_mut(&mut out, face_index)?;
    let (pu, pv) = surface_dims(surf)?;
    if v_col >= pv {
        return Err(format!(
            "hull column v={v_col}: out of bounds for polesV={pv}"
        ));
    }
    let primary: Vec<usize> = (0..pu).map(|u| u * pv + v_col).collect();
    let anchors: Vec<[f64; 3]> = primary.iter().map(|&i| to_arr(surf.poles[i])).collect();
    let mid_u = pu / 2;
    let world_delta = surface_cv_world_delta(surf, mid_u, v_col, mode, delta)?;
    apply_weighted_deltas(
        &mut surf.poles,
        &anchors,
        &primary,
        world_delta,
        proportional,
    );
    Ok(out)
}

fn validate_delta(delta: [f64; 3], label: &str) -> Result<(), String> {
    if delta.iter().any(|c| !c.is_finite()) {
        return Err(format!(
            "{label}: delta {delta:?} must contain finite coordinates"
        ));
    }
    Ok(())
}

fn validate_proportional(proportional: Option<ProportionalFalloffConfig>) -> Result<(), String> {
    if let Some(cfg) = proportional
        && (!cfg.radius.is_finite() || cfg.radius < 0.0)
    {
        return Err(format!(
            "proportional radius {}: expected finite non-negative value",
            cfg.radius
        ));
    }
    Ok(())
}

fn surface_mut(
    body: &mut BrepBodyModel,
    face_index: usize,
) -> Result<&mut BsplineSurfaceModel, String> {
    let face_count = body.faces.len();
    let face = body
        .faces
        .get_mut(face_index)
        .ok_or_else(|| format!("face index {face_index}: out of bounds for {face_count} faces"))?;
    let kind = face.surface.kind.clone();
    face.surface
        .bspline
        .as_mut()
        .ok_or_else(|| format!("face {face_index}: expected bspline surface, got {kind:?}"))
}

fn curve_mut(
    body: &mut BrepBodyModel,
    edge_index: usize,
) -> Result<&mut BsplineCurveModel, String> {
    let edge_count = body.edges.len();
    let edge = body
        .edges
        .get_mut(edge_index)
        .ok_or_else(|| format!("edge index {edge_index}: out of bounds for {edge_count} edges"))?;
    let kind = edge.curve.kind.clone();
    edge.curve
        .bspline
        .as_mut()
        .ok_or_else(|| format!("edge {edge_index}: expected bspline curve, got {kind:?}"))
}

fn apply_weighted_deltas(
    poles: &mut [BsplinePoint3],
    anchors: &[[f64; 3]],
    primary_indices: &[usize],
    world_delta: [f64; 3],
    proportional: Option<ProportionalFalloffConfig>,
) {
    let Some(cfg) = proportional.filter(|c| c.radius > 0.0) else {
        for &idx in primary_indices {
            offset_pole(&mut poles[idx], world_delta, 1.0);
        }
        return;
    };
    for (idx, pole) in poles.iter_mut().enumerate() {
        let w = if primary_indices.contains(&idx) {
            1.0
        } else {
            let p = to_arr(*pole);
            let min_d = anchors
                .iter()
                .map(|&a| vec3::dist(p, a))
                .fold(f64::INFINITY, f64::min);
            cfg.falloff.weight(min_d, cfg.radius)
        };
        if w > 0.0 {
            offset_pole(pole, world_delta, w);
        }
    }
}

fn offset_pole(pole: &mut BsplinePoint3, delta: [f64; 3], weight: f64) {
    pole.x += delta[0] * weight;
    pole.y += delta[1] * weight;
    pole.z += delta[2] * weight;
}

fn sync_endpoint_vertex(
    body: &mut BrepBodyModel,
    v_idx: i32,
    old_pos: [f64; 3],
    new_pos: [f64; 3],
) {
    if v_idx < 0 {
        return;
    }
    if let Some(vert) = body.vertices.get_mut(v_idx as usize)
        && vert.position.len() == 3
    {
        let cur = [vert.position[0], vert.position[1], vert.position[2]];
        if vec3::dist(cur, old_pos) <= VERTEX_SNAP_EPS {
            vert.position = new_pos.to_vec();
        }
    }
}

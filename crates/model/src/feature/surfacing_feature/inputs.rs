// SPDX-License-Identifier: GPL-2.0-only
//! Document geometry references and resolvers for associative Class-A surfacing features
//! (Section 1 / S14; #4251, #4252, #4253, #4254, #4261).

use crate::feature::non_parametric_base::BrepBodyModel;
use crate::feature::work_geometry::WorkGeometryDefinition;
use crate::feature::work_plane::{WorkPlaneOrigin, WorkPlaneResolver};
use crate::history::DocumentSnapshot;
use crate::sketch::{Sketch2D, SketchPlane};
use crate::surfacing::curves::NurbsCurve3D;
use crate::surfacing::primary_surfaces::NurbsSurfacePatch;
use crate::vec3;
use serde::{Deserialize, Serialize};
use std::f64::consts::{FRAC_1_SQRT_2, TAU};

/// Reference to existing geometry in the active Part document (sketch curve, model edge,
/// surface body/face, or work plane) used as an associative surfacing input (Section 1 / S14).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub enum SurfacingGeometryRef {
    /// Curve inside an existing 2D or 3D sketch by sketch name (e.g. `"Sketch1"`).
    SketchCurve {
        sketch: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        entity_index: Option<usize>,
    },
    /// Boundary edge of an existing surfacing/body feature by feature name.
    ModelEdge {
        feature: String,
        #[serde(default)]
        edge_index: usize,
    },
    /// Existing surface body / face produced by a prior feature (e.g. `"Skin1"`, `"SurfacePrimitive1"`).
    SurfaceBody {
        feature: String,
        #[serde(default)]
        face_index: usize,
    },
    /// Existing origin or user work plane by name (e.g. `"XY Plane"`, `"Work Plane1"`).
    WorkPlane { plane: String },
}

/// Optional associative input geometry references persisted alongside a `SurfacingFeatureRecipe`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SurfacingInputRefs {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sketch_curve_refs: Vec<SurfacingGeometryRef>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub body_refs: Vec<SurfacingGeometryRef>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub face_refs: Vec<SurfacingGeometryRef>,
}

impl SurfacingInputRefs {
    /// Return `true` when no document geometry references are attached.
    pub fn is_empty(&self) -> bool {
        self.sketch_curve_refs.is_empty() && self.body_refs.is_empty() && self.face_refs.is_empty()
    }
}

/// Resolve a `SurfacingGeometryRef` (sketch curve or model edge) into a 3D `NurbsCurve3D`
/// from the active Part `DocumentSnapshot`.
pub fn resolve_curve_ref(
    snapshot: &DocumentSnapshot,
    r: &SurfacingGeometryRef,
) -> Result<NurbsCurve3D, String> {
    match r {
        SurfacingGeometryRef::SketchCurve {
            sketch,
            entity_index,
        } => resolve_sketch_curve(snapshot, sketch, entity_index.unwrap_or(0)),
        SurfacingGeometryRef::ModelEdge {
            feature,
            edge_index,
        } => resolve_model_edge(snapshot, feature, *edge_index),
        other => Err(format!(
            "expected sketchCurve or modelEdge reference, got {other:?}"
        )),
    }
}

/// Follow the in-place edit chain in `snapshot` starting at `feature_name` (optionally stopping
/// before `before_feature`) to return the latest `SurfacingFeatureDefinition` owning that body.
pub(crate) fn resolve_latest_surfacing_feature<'a>(
    snapshot: &'a DocumentSnapshot,
    feature_name: &str,
    before_feature: Option<crate::feature::FeatureId>,
) -> Result<&'a super::SurfacingFeatureDefinition, String> {
    let features = snapshot.work_geometry.features();
    let end_idx = match before_feature {
        Some(stop_id) => features
            .iter()
            .position(|f| f.id() == stop_id)
            .unwrap_or(features.len()),
        None => features.len(),
    };
    let slice = &features[..end_idx];
    let start_idx = slice
        .iter()
        .position(|f| f.name() == feature_name)
        .ok_or_else(|| {
            format!("referenced surface feature {feature_name:?} not found in document")
        })?;
    let WorkGeometryDefinition::Surfacing(initial_def) = slice[start_idx].definition() else {
        return Err(format!(
            "referenced feature {feature_name:?} is not a surfacing feature"
        ));
    };
    let mut current_def: &super::SurfacingFeatureDefinition = initial_def;
    let mut current_name = slice[start_idx].name();
    let root_name = current_name;
    for later in &slice[(start_idx + 1)..] {
        if let WorkGeometryDefinition::Surfacing(def) = later.definition()
            && let Some(target) = def.in_place_target_feature_name()
            && (target == current_name || target == root_name)
        {
            current_def = def;
            current_name = later.name();
        }
    }
    Ok(current_def)
}

/// Resolve a `SurfacingGeometryRef` (surface body/face) into its latest `(NurbsSurfacePatch, Option<BrepBodyModel>)`
/// from the active Part `DocumentSnapshot`. The `BrepBodyModel` is returned as `Some` when the
/// latest evaluated body carries existing trim loops (CAR-02).
pub fn resolve_surface_body_ref(
    snapshot: &DocumentSnapshot,
    r: &SurfacingGeometryRef,
) -> Result<(NurbsSurfacePatch, Option<BrepBodyModel>), String> {
    resolve_surface_body_ref_before(snapshot, r, None)
}

/// Resolve a `SurfacingGeometryRef` strictly before `before_feature` (used during deterministic replay).
pub(crate) fn resolve_surface_body_ref_before(
    snapshot: &DocumentSnapshot,
    r: &SurfacingGeometryRef,
    before_feature: Option<crate::feature::FeatureId>,
) -> Result<(NurbsSurfacePatch, Option<BrepBodyModel>), String> {
    let (feature_name, face_index) = match r {
        SurfacingGeometryRef::SurfaceBody {
            feature,
            face_index,
        } => (feature.as_str(), *face_index),
        other => {
            return Err(format!("expected surfaceBody reference, got {other:?}"));
        }
    };
    let def = resolve_latest_surfacing_feature(snapshot, feature_name, before_feature)?;
    if let Ok(patch) = def.operation().build_patch() {
        return Ok((patch, None));
    }
    let body = def.operation().build_body_model()?;
    let face = body.faces.get(face_index).ok_or_else(|| {
        format!(
            "referenced feature {feature_name:?}: face_index {face_index} out of range 0..{}",
            body.faces.len()
        )
    })?;
    let bspline = face.surface.bspline.as_ref().ok_or_else(|| {
        format!("referenced feature {feature_name:?}: face[{face_index}] has no NURBS surface")
    })?;
    let patch =
        NurbsSurfacePatch::from_bspline_surface_model(bspline).map_err(|e| e.to_string())?;
    let has_trims = body.faces.iter().any(|f| !f.loops.is_empty());
    Ok((patch, has_trims.then_some(body)))
}

/// Resolve a `SurfacingGeometryRef` (surface body/face) into a `NurbsSurfacePatch`
/// from the active Part `DocumentSnapshot` (following any in-place surfacing edits).
pub fn resolve_surface_ref(
    snapshot: &DocumentSnapshot,
    r: &SurfacingGeometryRef,
) -> Result<NurbsSurfacePatch, String> {
    resolve_surface_body_ref(snapshot, r).map(|(patch, _)| patch)
}

/// Resolve a `WorkPlane` reference into `(origin, normal)` from the active Part `DocumentSnapshot`.
pub fn resolve_work_plane_ref(
    snapshot: &DocumentSnapshot,
    r: &SurfacingGeometryRef,
) -> Result<([f64; 3], [f64; 3]), String> {
    let plane_name = match r {
        SurfacingGeometryRef::WorkPlane { plane } => plane.trim(),
        other => return Err(format!("expected workPlane reference, got {other:?}")),
    };
    match plane_name.to_ascii_lowercase().as_str() {
        "xy plane" | "xy" => {
            let p = WorkPlaneOrigin::XY.plane();
            return Ok((p.recipe().origin, p.normal()));
        }
        "yz plane" | "yz" => {
            let p = WorkPlaneOrigin::YZ.plane();
            return Ok((p.recipe().origin, p.normal()));
        }
        "xz plane" | "xz" => {
            let p = WorkPlaneOrigin::XZ.plane();
            return Ok((p.recipe().origin, p.normal()));
        }
        _ => {}
    }
    let eval = snapshot
        .work_geometry
        .evaluate_work_geometry(&snapshot.parameters)
        .map_err(|e| format!("evaluate work planes for {plane_name:?}: {e}"))?;
    let record = snapshot
        .work_geometry
        .features()
        .iter()
        .find(|f| f.name() == plane_name)
        .ok_or_else(|| format!("referenced work plane {plane_name:?} not found in document"))?;
    let plane = eval
        .plane(record.id())
        .map_err(|e| format!("work plane {plane_name:?}: {e}"))?;
    Ok((plane.recipe().origin, plane.normal()))
}

fn resolve_sketch_curve(
    snapshot: &DocumentSnapshot,
    sketch_name: &str,
    entity_index: usize,
) -> Result<NurbsCurve3D, String> {
    let placed = snapshot
        .sketches
        .sketches()
        .iter()
        .find(|s| s.name() == sketch_name)
        .ok_or_else(|| format!("referenced sketch {sketch_name:?} not found in document"))?;
    let eval = snapshot
        .work_geometry
        .evaluate_work_geometry(&snapshot.parameters)
        .ok();
    let plane = placed
        .plane(
            eval.as_ref()
                .map(|e| e as &dyn crate::feature::work_plane::WorkPlaneResolver),
        )
        .map_err(|e| format!("resolve plane of sketch {sketch_name:?}: {e}"))?;
    let curves = extract_sketch2d_curves(placed.geometry(), plane)?;
    curves
        .into_iter()
        .nth(entity_index)
        .ok_or_else(|| format!("sketch {sketch_name:?} has no curve at entityIndex {entity_index}"))
}

fn resolve_model_edge(
    snapshot: &DocumentSnapshot,
    feature_name: &str,
    edge_index: usize,
) -> Result<NurbsCurve3D, String> {
    if let Some(record) = snapshot
        .work_geometry
        .features()
        .iter()
        .find(|f| f.name() == feature_name)
        && let WorkGeometryDefinition::Surfacing(def) = record.definition()
        && let super::SurfacingOperation::Curve3D { curve, .. } = def.operation()
    {
        return Ok(curve.clone());
    }
    let patch = resolve_surface_ref(
        snapshot,
        &SurfacingGeometryRef::SurfaceBody {
            feature: feature_name.to_string(),
            face_index: 0,
        },
    )?;
    let (u0, u1) = patch.u_domain();
    let (v0, v1) = patch.v_domain();
    let samples = 8usize;
    let pts: Vec<[f64; 3]> = (0..=samples)
        .map(|i| {
            let t = (i as f64) / (samples as f64);
            match edge_index % 4 {
                0 => patch.eval(u0 + t * (u1 - u0), v0),
                1 => patch.eval(u1, v0 + t * (v1 - v0)),
                2 => patch.eval(u0 + t * (u1 - u0), v1),
                _ => patch.eval(u0, v0 + t * (v1 - v0)),
            }
        })
        .collect();
    NurbsCurve3D::from_cvs(3.min(pts.len() - 1), pts, None)
}

fn extract_sketch2d_curves(
    geom: &Sketch2D,
    plane: SketchPlane,
) -> Result<Vec<NurbsCurve3D>, String> {
    let rec = plane.recipe();
    let to_3d = |p: [f64; 2]| -> [f64; 3] {
        vec3::add(
            rec.origin,
            vec3::add(vec3::scale(rec.x_axis, p[0]), vec3::scale(rec.y_axis, p[1])),
        )
    };
    let mut out = Vec::new();
    for line in geom.lines() {
        let p0 = geom
            .point(line.endpoints[0])
            .map_err(|e| e.to_string())?
            .position;
        let p1 = geom
            .point(line.endpoints[1])
            .map_err(|e| e.to_string())?
            .position;
        out.push(NurbsCurve3D::line(to_3d(p0), to_3d(p1)));
    }
    for spline in geom.splines() {
        let mut pts = Vec::with_capacity(spline.points().len());
        for &pid in spline.points() {
            let p = geom.point(pid).map_err(|e| e.to_string())?.position;
            pts.push(to_3d(p));
        }
        if pts.len() >= 2 {
            let deg = 3.min(pts.len() - 1);
            out.push(NurbsCurve3D::from_cvs(deg, pts, None)?);
        }
    }
    for arc in geom.arcs() {
        let c = geom.point(arc.center).map_err(|e| e.to_string())?.position;
        let s = geom.point(arc.start).map_err(|e| e.to_string())?.position;
        let e = geom.point(arc.end).map_err(|e| e.to_string())?.position;
        let r = (s[0] - c[0]).hypot(s[1] - c[1]);
        if r > 1e-9 {
            let a0 = (s[1] - c[1]).atan2(s[0] - c[0]);
            let a1 = (e[1] - c[1]).atan2(e[0] - c[0]);
            let mut sweep = if arc.counter_clockwise {
                a1 - a0
            } else {
                a0 - a1
            };
            if sweep <= 0.0 {
                sweep += TAU;
            }
            let sign = if arc.counter_clockwise { 1.0 } else { -1.0 };
            let pts: Vec<[f64; 3]> = (0..=8)
                .map(|i| {
                    let ang = a0 + sign * sweep * (i as f64) / 8.0;
                    to_3d([c[0] + r * ang.cos(), c[1] + r * ang.sin()])
                })
                .collect();
            out.push(NurbsCurve3D::from_cvs(3, pts, None)?);
        }
    }
    for circle in geom.circles() {
        let c = geom
            .point(circle.center)
            .map_err(|e| e.to_string())?
            .position;
        let r = circle.radius;
        let w = FRAC_1_SQRT_2;
        let pts = vec![
            to_3d([c[0] + r, c[1]]),
            to_3d([c[0] + r, c[1] + r]),
            to_3d([c[0], c[1] + r]),
            to_3d([c[0] - r, c[1] + r]),
            to_3d([c[0] - r, c[1]]),
            to_3d([c[0] - r, c[1] - r]),
            to_3d([c[0], c[1] - r]),
            to_3d([c[0] + r, c[1] - r]),
            to_3d([c[0] + r, c[1]]),
        ];
        out.push(NurbsCurve3D::from_explicit(
            2,
            pts,
            Some(vec![1.0, w, 1.0, w, 1.0, w, 1.0, w, 1.0]),
            vec![
                0.0, 0.0, 0.0, 0.25, 0.25, 0.5, 0.5, 0.75, 0.75, 1.0, 1.0, 1.0,
            ],
        )?);
    }
    Ok(out)
}

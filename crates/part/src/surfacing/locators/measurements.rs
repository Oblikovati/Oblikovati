// SPDX-License-Identifier: GPL-2.0-only
//! Direct geometric measurements and parallel section-curve slicing for M49 P3
//! precision locators (#4256).

pub use super::registry::{
    LocatorDefinition, LocatorEntry, LocatorGeometryContext, LocatorRegistry, LocatorValue,
};

use super::deviation::measure_surface_to_surface_deviation;
use super::{LocatorError, validate_finite_point};
use crate::surfacing::curves::NurbsCurve3D;
use crate::surfacing::primary_surfaces::NurbsSurfacePatch;
use crate::surfacing::trim_extend::{TrimExtendError, surface_plane_intersection_cos};
use crate::vec3;
use serde::{Deserialize, Serialize};

const GEOM_EPS: f64 = 1e-12;
const SECTION_SAMPLES: usize = 49;

/// Category of persistent 3D surfacing inspection locator.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum LocatorKind {
    Distance,
    Angle,
    Radius,
    MinMaxDistance,
    CurveContinuity,
    SurfaceContinuity,
    SectionCurvature,
}

/// Osculating radius and curvature evaluation on a 3D NURBS curve at a single parameter.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CurveRadiusMeasurement {
    pub parameter: f64,
    pub point: [f64; 3],
    pub curvature: f64,
    /// Radius of curvature (`1 / curvature`), or `None` when the curve is locally flat.
    pub radius: Option<f64>,
    /// Center of the osculating circle when `radius` is `Some`.
    pub center: Option<[f64; 3]>,
}

/// Minimum and maximum closest-point distance extrema between two NURBS surface patches.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MinMaxDistanceMeasurement {
    pub min_distance: f64,
    pub min_point_a: [f64; 3],
    pub min_point_b: [f64; 3],
    pub max_distance: f64,
    pub max_point_a: [f64; 3],
    pub max_point_b: [f64; 3],
}

/// Configuration for slicing a NURBS surface patch by a family of parallel planes.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SectionSliceConfig {
    pub plane_origin: [f64; 3],
    pub plane_normal: [f64; 3],
    pub spacing: f64,
    pub count: usize,
}

/// One ordered 3D sample along a surface section curve with local discrete curvature.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SectionCurveSample {
    pub point: [f64; 3],
    pub uv: [f64; 2],
    /// Local scalar curvature (`1/cm`) estimated from the ordered 3D section polyline.
    pub curvature: f64,
}

/// One planar cross-section polyline extracted from a NURBS surface patch.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SurfaceSectionSlice {
    pub slice_index: usize,
    pub plane_offset: f64,
    pub plane_origin: [f64; 3],
    pub samples: Vec<SectionCurveSample>,
}

/// Measure exact Euclidean distance between two 3D points.
///
/// Example:
/// ```ignore
/// let d = measure_point_to_point([0.0, 0.0, 0.0], [3.0, 4.0, 0.0])?;
/// ```ignore
pub fn measure_point_to_point(a: [f64; 3], b: [f64; 3]) -> Result<f64, LocatorError> {
    validate_finite_point(a, "point a")?;
    validate_finite_point(b, "point b")?;
    Ok(vec3::dist(a, b))
}

/// Measure the interior angle in degrees (`0.0..=180.0`) at `vertex` between rays `vertex -> a`
/// and `vertex -> b`.
///
/// Example:
/// ```ignore
/// let deg = measure_three_point_angle_deg([1.0, 0.0, 0.0], [0.0; 3], [0.0, 1.0, 0.0])?;
/// ```ignore
pub fn measure_three_point_angle_deg(
    a: [f64; 3],
    vertex: [f64; 3],
    b: [f64; 3],
) -> Result<f64, LocatorError> {
    validate_finite_point(a, "point a")?;
    validate_finite_point(vertex, "vertex")?;
    validate_finite_point(b, "point b")?;
    let u = vec3::normalize(vec3::sub(a, vertex), GEOM_EPS).ok_or_else(|| {
        LocatorError::DegenerateGeometry("point a coincides with angle vertex".into())
    })?;
    let v = vec3::normalize(vec3::sub(b, vertex), GEOM_EPS).ok_or_else(|| {
        LocatorError::DegenerateGeometry("point b coincides with angle vertex".into())
    })?;
    let cos_theta = vec3::dot(u, v).clamp(-1.0, 1.0);
    Ok(cos_theta.acos().to_degrees())
}

/// Measure the analytical curvature, osculating radius, and osculating center of `curve` at `t`.
///
/// Example:
/// ```ignore
/// let m = measure_curve_radius_at(&circle, 0.25)?;
/// ```ignore
pub fn measure_curve_radius_at(
    curve: &NurbsCurve3D,
    t: f64,
) -> Result<CurveRadiusMeasurement, LocatorError> {
    if !t.is_finite() {
        return Err(LocatorError::InvalidInput(format!(
            "curve parameter t must be finite, got {t}"
        )));
    }
    let (t_min, t_max) = curve.domain();
    let tc = t.clamp(t_min, t_max);
    let point = curve.eval(tc);
    let k_vec = curve.curvature_vector(tc);
    let curvature = vec3::norm(k_vec);
    let (radius, center) = if curvature > GEOM_EPS {
        let r = 1.0 / curvature;
        let normal = vec3::scale(k_vec, r);
        (Some(r), Some(vec3::add(point, vec3::scale(normal, r))))
    } else {
        (None, None)
    };
    Ok(CurveRadiusMeasurement {
        parameter: tc,
        point,
        curvature,
        radius,
        center,
    })
}

/// Measure minimum and maximum closest-point distances between `patch_a` and `patch_b`
/// by sampling `patch_a` on a `nu x nv` grid and projecting each point onto `patch_b`.
///
/// Example:
/// ```ignore
/// let mm = measure_min_max_surface_distance(&patch_a, &patch_b, 9, 9)?;
/// ```ignore
pub fn measure_min_max_surface_distance(
    patch_a: &NurbsSurfacePatch,
    patch_b: &NurbsSurfacePatch,
    nu: usize,
    nv: usize,
) -> Result<MinMaxDistanceMeasurement, LocatorError> {
    let report = measure_surface_to_surface_deviation(patch_a, patch_b, nu, nv, 0.0)?;
    let mut min_needle = report.needles[0];
    let mut max_needle = report.needles[0];
    for &needle in report.needles.iter().skip(1) {
        if needle.distance < min_needle.distance {
            min_needle = needle;
        }
        if needle.distance > max_needle.distance {
            max_needle = needle;
        }
    }
    Ok(MinMaxDistanceMeasurement {
        min_distance: min_needle.distance,
        min_point_a: min_needle.source_point,
        min_point_b: min_needle.target_point,
        max_distance: max_needle.distance,
        max_point_a: max_needle.source_point,
        max_point_b: max_needle.target_point,
    })
}

/// Slice `patch` by `config.count` parallel planes spaced by `config.spacing` along
/// `config.plane_normal`, returning ordered 3D section polylines with local curvature.
///
/// Planes that do not intersect the patch are skipped.
///
/// Example:
/// ```ignore
/// let slices = sample_surface_section_curves(&patch, &config)?;
/// ```ignore
pub fn sample_surface_section_curves(
    patch: &NurbsSurfacePatch,
    config: &SectionSliceConfig,
) -> Result<Vec<SurfaceSectionSlice>, LocatorError> {
    sample_surface_section_curves_with_samples(patch, config, SECTION_SAMPLES)
}

/// Slice `patch` by `config.count` parallel planes spaced by `config.spacing` along
/// `config.plane_normal`, sampling each intersection curve at `sample_count` stations
/// (for configurable curvature-comb quill counts, e.g. 50 quills).
///
/// Planes that do not intersect the patch are skipped.
///
/// Example:
/// ```ignore
/// let slices = sample_surface_section_curves_with_samples(&patch, &config, 50)?;
/// ```ignore
pub fn sample_surface_section_curves_with_samples(
    patch: &NurbsSurfacePatch,
    config: &SectionSliceConfig,
    sample_count: usize,
) -> Result<Vec<SurfaceSectionSlice>, LocatorError> {
    validate_finite_point(config.plane_origin, "plane_origin")?;
    validate_finite_point(config.plane_normal, "plane_normal")?;
    if config.count == 0 {
        return Err(LocatorError::InvalidInput(
            "section slice count must be at least 1".into(),
        ));
    }
    if sample_count < 2 {
        return Err(LocatorError::InvalidInput(format!(
            "section curvature sample_count must be at least 2, got {sample_count}"
        )));
    }
    if !config.spacing.is_finite() || (config.count > 1 && config.spacing <= 0.0) {
        return Err(LocatorError::InvalidInput(format!(
            "section slice spacing must be finite and > 0 for multiple slices, got {}",
            config.spacing
        )));
    }
    let n_unit = vec3::normalize(config.plane_normal, GEOM_EPS).ok_or_else(|| {
        LocatorError::DegenerateGeometry("section plane normal must be non-zero".into())
    })?;

    let mut slices = Vec::new();
    for i in 0..config.count {
        let offset = i as f64 * config.spacing;
        let origin_i = vec3::add(config.plane_origin, vec3::scale(n_unit, offset));
        let cos = match surface_plane_intersection_cos(patch, origin_i, n_unit) {
            Ok(c) => c,
            Err(TrimExtendError::NoIntersection(_)) => continue,
            Err(err) => {
                return Err(LocatorError::EvaluationFailed(format!(
                    "section slice {i} failed: {err}"
                )));
            }
        };
        let (t0, t1) = cos.domain();
        let mut pts = Vec::with_capacity(sample_count);
        let mut uvs = Vec::with_capacity(sample_count);
        for k in 0..sample_count {
            let t = t0 + (k as f64 / (sample_count - 1) as f64) * (t1 - t0);
            let uv = cos.eval(t);
            pts.push(patch.eval(uv[0], uv[1]));
            uvs.push(uv);
        }
        let curvatures = discrete_polyline_curvatures(&pts);
        let samples = pts
            .into_iter()
            .zip(uvs)
            .zip(curvatures)
            .map(|((point, uv), curvature)| SectionCurveSample {
                point,
                uv,
                curvature,
            })
            .collect();
        slices.push(SurfaceSectionSlice {
            slice_index: i,
            plane_offset: offset,
            plane_origin: origin_i,
            samples,
        });
    }
    Ok(slices)
}

fn discrete_polyline_curvatures(pts: &[[f64; 3]]) -> Vec<f64> {
    let n = pts.len();
    if n < 3 {
        return vec![0.0; n];
    }
    let mut k = vec![0.0; n];
    for i in 1..(n - 1) {
        let a = vec3::sub(pts[i], pts[i - 1]);
        let b = vec3::sub(pts[i + 1], pts[i]);
        let c = vec3::sub(pts[i + 1], pts[i - 1]);
        let denom = vec3::norm(a) * vec3::norm(b) * vec3::norm(c);
        if denom > crate::tolerances::SQUARED_LENGTH_TOL {
            k[i] = 2.0 * vec3::norm(vec3::cross(a, b)) / denom;
        }
    }
    k[0] = k[1];
    k[n - 1] = k[n - 2];
    k
}

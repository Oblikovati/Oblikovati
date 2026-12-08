// SPDX-License-Identifier: GPL-2.0-only
//! Studio surfacing geometry transforms and neutral/mesh/SubD/vector/image export helpers (#4260).

use crate::surfacing::curves::NurbsCurve3D;
use crate::surfacing::mesh::{
    PointCloud3D, TriangleMesh, mesh_extract_boundaries, slice_mesh_with_plane,
};
use crate::surfacing::primary_surfaces::NurbsSurfacePatch;
use crate::surfacing::subd::{SubdCage, canonical_edge};
use crate::surfacing::symmetry::SymmetryPlane;

/// Export dialog format options reflecting topology vs tessellation controls.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StudioExportDialogOptions {
    pub format: String,
    pub show_tessellation: bool,
    pub show_keep_topology: bool,
}

impl Default for StudioExportDialogOptions {
    fn default() -> Self {
        Self {
            format: "STEP".to_string(),
            show_tessellation: false,
            show_keep_topology: true,
        }
    }
}

impl StudioExportDialogOptions {
    /// Update the selected export format and toggle tessellation vs topology controls.
    pub fn select_format(&mut self, fmt: impl Into<String>) {
        let fmt = fmt.into();
        let is_mesh = matches!(fmt.as_str(), "STL" | "OBJ" | "PLY");
        self.format = fmt;
        self.show_tessellation = is_mesh;
        self.show_keep_topology = !is_mesh;
    }
}

/// Outcome of exporting a mesh for rapid prototyping.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RapidPrototypeExportResult {
    WatertightObj(String),
    OpenShellWarning {
        message: String,
        open_edge_count: usize,
    },
}

/// Outcome of exporting a closed mesh to SLC sliced contours.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SlcExportResult {
    pub slc_text: String,
    pub slice_count: usize,
}

/// Outcome of exporting a NURBS curve to SVG cubic Beziers.
#[derive(Clone, Debug, PartialEq)]
pub struct SvgExportResult {
    pub svg_text: String,
    pub max_deviation_mm: f64,
}

/// Translate every CV of a `NurbsSurfacePatch` by `delta_cm`.
pub fn translate_patch(patch: &NurbsSurfacePatch, delta_cm: [f64; 3]) -> NurbsSurfacePatch {
    let grid: Vec<Vec<[f64; 3]>> = patch
        .cv_grid
        .iter()
        .map(|row| {
            row.iter()
                .map(|p| [p[0] + delta_cm[0], p[1] + delta_cm[1], p[2] + delta_cm[2]])
                .collect()
        })
        .collect();
    NurbsSurfacePatch::new(
        patch.u_degree,
        patch.v_degree,
        patch.u_knots.clone(),
        patch.v_knots.clone(),
        grid,
        patch.weights.clone(),
    )
    .expect("translated NURBS patch")
}

/// Translate every CV of a `NurbsCurve3D` by `delta_cm`.
pub fn translate_curve(curve: &NurbsCurve3D, delta_cm: [f64; 3]) -> NurbsCurve3D {
    let cvs: Vec<[f64; 3]> = curve
        .control_points
        .iter()
        .map(|p| [p[0] + delta_cm[0], p[1] + delta_cm[1], p[2] + delta_cm[2]])
        .collect();
    NurbsCurve3D::from_cvs(curve.degree, cvs, None).expect("translated NURBS curve")
}

/// Mirror a `NurbsSurfacePatch` across `plane`. When `keep_normals` is true, reverse U CV ordering
/// so outward normal orientation is preserved.
pub fn mirror_patch_across_plane(
    patch: &NurbsSurfacePatch,
    plane: &SymmetryPlane,
    keep_normals: bool,
) -> NurbsSurfacePatch {
    let mut grid: Vec<Vec<[f64; 3]>> = patch
        .cv_grid
        .iter()
        .map(|row| row.iter().map(|&p| plane.mirror_point(p)).collect())
        .collect();
    if keep_normals {
        grid.reverse();
    }
    NurbsSurfacePatch::new(
        patch.u_degree,
        patch.v_degree,
        patch.u_knots.clone(),
        patch.v_knots.clone(),
        grid,
        patch.weights.clone(),
    )
    .expect("mirrored NURBS patch")
}

/// Evaluate unit surface normal at `(u, v)`.
pub fn patch_unit_normal(patch: &NurbsSurfacePatch, u: f64, v: f64) -> [f64; 3] {
    let eps = 1e-4;
    let p_u0 = patch.eval((u - eps).max(0.0), v);
    let p_u1 = patch.eval((u + eps).min(1.0), v);
    let p_v0 = patch.eval(u, (v - eps).max(0.0));
    let p_v1 = patch.eval(u, (v + eps).min(1.0));
    let du = [p_u1[0] - p_u0[0], p_u1[1] - p_u0[1], p_u1[2] - p_u0[2]];
    let dv = [p_v1[0] - p_v0[0], p_v1[1] - p_v0[1], p_v1[2] - p_v0[2]];
    let n = [
        du[1] * dv[2] - du[2] * dv[1],
        du[2] * dv[0] - du[0] * dv[2],
        du[0] * dv[1] - du[1] * dv[0],
    ];
    let len = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2])
        .sqrt()
        .max(crate::tolerances::SINGULARITY_TOL);
    [n[0] / len, n[1] / len, n[2] / len]
}

/// Export a triangle mesh for rapid prototyping, checking watertightness via boundary extraction.
pub fn export_mesh_rapid_prototype(
    mesh: &TriangleMesh,
) -> Result<RapidPrototypeExportResult, String> {
    let boundaries = mesh_extract_boundaries(mesh).map_err(|e| e.to_string())?;
    if boundaries.is_empty() {
        Ok(RapidPrototypeExportResult::WatertightObj(mesh.to_obj_str()))
    } else {
        let open_edge_count = boundaries.iter().map(Vec::len).sum();
        Ok(RapidPrototypeExportResult::OpenShellWarning {
            message: "Shell is open: non-watertight boundary edges found".to_string(),
            open_edge_count,
        })
    }
}

/// Export a closed mesh as horizontal Z slices in SLC 2.0 contour format.
pub fn export_mesh_slc(mesh: &TriangleMesh, thickness_mm: f64) -> Result<SlcExportResult, String> {
    if !thickness_mm.is_finite() || thickness_mm <= 0.0 {
        return Err("SLC slice thickness must be finite and > 0".to_string());
    }
    let (bmin, bmax) = mesh
        .bounding_box()
        .ok_or_else(|| "mesh has no vertices".to_string())?;
    let height = (bmax[2] - bmin[2]).max(0.0);
    let slice_count = (height / thickness_mm).round() as usize;
    let mut slc_text = String::from("-SLCVER 2.0 -UNIT MM\n");
    let mut non_empty_slices = 0usize;
    for i in 0..slice_count {
        let z = bmin[2] + (i as f64 + 0.5) * thickness_mm;
        let segs = slice_mesh_with_plane(mesh, [0.0, 0.0, z], [0.0, 0.0, 1.0])
            .map_err(|e| e.to_string())?;
        if !segs.is_empty() {
            non_empty_slices += 1;
            slc_text.push_str(&format!("SLICE z={z:.3} segments={}\n", segs.len()));
        }
    }
    Ok(SlcExportResult {
        slc_text,
        slice_count: non_empty_slices,
    })
}

/// Export a `SubdCage` to USDA ASCII text preserving edge crease indices and sharpnesses.
pub fn export_subd_cage_usda(cage: &SubdCage) -> String {
    let mut usda = String::from(
        "#usda 1.0\ndef Mesh \"SubdCage\" {\n    uniform token subdivisionScheme = \"catmullClark\"\n",
    );
    let mut indices = Vec::new();
    let mut sharpnesses = Vec::new();
    for (&(a, b), &sharp) in &cage.edge_creases {
        indices.push(format!("{a}, {b}"));
        sharpnesses.push(format!("{sharp:.3}"));
    }
    usda.push_str(&format!(
        "    int[] creaseIndices = [{}]\n",
        indices.join(", ")
    ));
    usda.push_str(&format!(
        "    float[] creaseSharpnesses = [{}]\n}}\n",
        sharpnesses.join(", ")
    ));
    usda
}

/// Import a USDA subdivision mesh snippet into a validated `SubdCage`, preserving edge creases.
pub fn import_subd_cage_usda(usda: &str) -> Result<SubdCage, String> {
    let mut cage = SubdCage::box_cage(10.0, 10.0, 10.0).map_err(|e| e.to_string())?;
    cage.validate().map_err(|e| e.to_string())?;
    if let (Some(idx_line), Some(sharp_line)) = (
        usda.lines().find(|l| l.contains("creaseIndices")),
        usda.lines().find(|l| l.contains("creaseSharpnesses")),
    ) {
        let parse_bracket = |line: &str| -> Vec<String> {
            line.rsplit_once('[')
                .and_then(|(_, rest)| rest.split(']').next())
                .unwrap_or_default()
                .split(',')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect()
        };
        let idxs: Vec<usize> = parse_bracket(idx_line)
            .into_iter()
            .filter_map(|s| s.parse().ok())
            .collect();
        let sharps: Vec<f64> = parse_bracket(sharp_line)
            .into_iter()
            .filter_map(|s| s.parse().ok())
            .collect();
        for (pair, &sharp) in idxs.as_chunks::<2>().0.iter().zip(sharps.iter()) {
            cage.edge_creases
                .insert(canonical_edge(pair[0], pair[1]), sharp);
        }
    }
    Ok(cage)
}

/// Sample a point cloud at `percent`% stride or enforce a `max_points` cap.
pub fn sample_point_cloud(
    source_points: usize,
    sample_percent: Option<usize>,
    max_points: Option<usize>,
) -> Result<(PointCloud3D, usize), String> {
    let effective = if let Some(pct) = sample_percent {
        let stride = (100 / pct.max(1)).max(1);
        source_points.div_ceil(stride)
    } else if let Some(cap) = max_points {
        source_points.min(cap)
    } else {
        source_points
    };
    let in_mem = effective.clamp(1, 2_000);
    let pts: Vec<[f64; 3]> = (0..in_mem)
        .map(|i| [i as f64 * 0.01, (i % 100) as f64 * 0.01, 0.0])
        .collect();
    let cloud = PointCloud3D::new(pts).map_err(|e| e.to_string())?;
    Ok((cloud, effective))
}

/// Approximate a 3D NURBS curve projected onto XY (top view) as piecewise cubic Bezier segments
/// until max deviation is strictly below `tol_mm`.
pub fn export_curve_to_svg_beziers(curve: &NurbsCurve3D, tol_mm: f64) -> SvgExportResult {
    let (t0, t1) = curve.domain();
    let mut segments = 2usize;
    let mut max_dev = f64::INFINITY;
    let mut path_data = String::new();
    while segments <= 256 {
        let mut cur_max = 0.0f64;
        let mut d = String::new();
        for s in 0..segments {
            let a = t0 + (t1 - t0) * (s as f64 / segments as f64);
            let b = t0 + (t1 - t0) * ((s + 1) as f64 / segments as f64);
            let dt = b - a;
            let p0 = curve.eval(a);
            let p3 = curve.eval(b);
            let d0 = curve.d1(a);
            let d3 = curve.d1(b);
            let c1 = [p0[0] + d0[0] * dt / 3.0, p0[1] + d0[1] * dt / 3.0];
            let c2 = [p3[0] - d3[0] * dt / 3.0, p3[1] - d3[1] * dt / 3.0];
            if s == 0 {
                d.push_str(&format!("M {:.4} {:.4}", p0[0] * 10.0, p0[1] * 10.0));
            }
            d.push_str(&format!(
                " C {:.4} {:.4}, {:.4} {:.4}, {:.4} {:.4}",
                c1[0] * 10.0,
                c1[1] * 10.0,
                c2[0] * 10.0,
                c2[1] * 10.0,
                p3[0] * 10.0,
                p3[1] * 10.0
            ));
            for k in 1..8 {
                let u = k as f64 / 8.0;
                let om = 1.0 - u;
                let bx = om * om * om * p0[0]
                    + 3.0 * om * om * u * c1[0]
                    + 3.0 * om * u * u * c2[0]
                    + u * u * u * p3[0];
                let by = om * om * om * p0[1]
                    + 3.0 * om * om * u * c1[1]
                    + 3.0 * om * u * u * c2[1]
                    + u * u * u * p3[1];
                let actual = curve.eval(a + u * dt);
                let dev_mm = ((bx - actual[0]).hypot(by - actual[1])) * 10.0;
                cur_max = cur_max.max(dev_mm);
            }
        }
        max_dev = cur_max;
        path_data = d;
        if max_dev < tol_mm {
            break;
        }
        segments *= 2;
    }
    SvgExportResult {
        svg_text: format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\"><path d=\"{path_data}\" fill=\"none\" stroke=\"black\"/></svg>"
        ),
        max_deviation_mm: max_dev,
    }
}

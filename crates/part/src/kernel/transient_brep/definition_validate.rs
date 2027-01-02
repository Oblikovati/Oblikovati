// SPDX-License-Identifier: GPL-2.0-only
//! Validation for bottom-up `BrepBodyModel` graphs including explicit NURBS (#4217, #4246).
use super::nurbs::{validate_bspline_curve, validate_bspline_curve2d, validate_bspline_surface};
use crate::feature::non_parametric_base::{BrepBodyModel, BrepCurveModel, BrepSurfaceModel};
use crate::tolerances::SINGULARITY_TOL;
use oblikovati_api::types::BrepDefinitionIssue;
use std::f64::consts::FRAC_PI_2;

fn issue(path: impl Into<String>, problem: impl Into<String>) -> BrepDefinitionIssue {
    BrepDefinitionIssue {
        path: path.into(),
        problem: problem.into(),
    }
}

pub(crate) fn validate_definition(def: &BrepBodyModel) -> Vec<BrepDefinitionIssue> {
    let mut issues = Vec::new();
    validate_vertices(&def.vertices, &mut issues);
    validate_edges(&def.edges, def.vertices.len(), &mut issues);
    validate_faces(&def.faces, def.edges.len(), &mut issues);
    validate_lumps(def, &mut issues);
    issues
}

fn validate_vertices(
    vertices: &[crate::feature::non_parametric_base::BrepVertexModel],
    issues: &mut Vec<BrepDefinitionIssue>,
) {
    for (i, v) in vertices.iter().enumerate() {
        if !valid_xyz(Some(&v.position)) {
            issues.push(issue(
                format!("vertices[{i}]"),
                "position must have 3 finite coordinates",
            ));
        }
    }
}

fn validate_edges(
    edges: &[crate::feature::non_parametric_base::BrepEdgeModel],
    vcount: usize,
    issues: &mut Vec<BrepDefinitionIssue>,
) {
    for (i, e) in edges.iter().enumerate() {
        if vcount > 0 || e.curve.kind != "bspline" {
            let (s, t) = (
                format!("edges[{i}].startVertex"),
                format!("edges[{i}].endVertex"),
            );
            check_index(e.start_vertex, vcount, &s, "vertex", issues);
            check_index(e.end_vertex, vcount, &t, "vertex", issues);
        }
        validate_curve(i, &e.curve, issues);
    }
}

fn check_index(
    idx: i32,
    len: usize,
    path: &str,
    label: &str,
    issues: &mut Vec<BrepDefinitionIssue>,
) {
    if idx < 0 || (idx as usize) >= len {
        issues.push(issue(
            path,
            format!("{label} index {idx} out of range 0..{len}"),
        ));
    }
}

fn validate_faces(
    faces: &[crate::feature::non_parametric_base::BrepFaceModel],
    ecount: usize,
    issues: &mut Vec<BrepDefinitionIssue>,
) {
    for (i, f) in faces.iter().enumerate() {
        validate_surface(i, &f.surface, issues);
        if f.loops.is_empty() && f.surface.kind != "bspline" {
            let msg =
                "face must have at least one loop (empty loops allowed only for bspline surfaces)";
            issues.push(issue(format!("faces[{i}].loops"), msg));
        }
        validate_face_loops(i, f, ecount, issues);
        validate_face_cos(i, f, issues);
    }
}

fn validate_face_loops(
    i: usize,
    f: &crate::feature::non_parametric_base::BrepFaceModel,
    ecount: usize,
    issues: &mut Vec<BrepDefinitionIssue>,
) {
    for (li, lp) in f.loops.iter().enumerate() {
        validate_loop_uses(&format!("faces[{i}].loops[{li}]"), &lp.uses, ecount, issues);
    }
}

fn validate_loop_uses(
    path: &str,
    uses: &[crate::feature::non_parametric_base::BrepEdgeUseModel],
    ecount: usize,
    issues: &mut Vec<BrepDefinitionIssue>,
) {
    if uses.is_empty() {
        issues.push(issue(path, "loop must have at least one edge use"));
    }
    for (ui, u) in uses.iter().enumerate() {
        validate_edge_use(u, &format!("{path}.uses[{ui}]"), ecount, issues);
    }
}

fn validate_edge_use(
    u: &crate::feature::non_parametric_base::BrepEdgeUseModel,
    path: &str,
    ecount: usize,
    issues: &mut Vec<BrepDefinitionIssue>,
) {
    if let Some(pcurve) = &u.pcurve {
        if let Err(problem) = validate_bspline_curve2d(pcurve, path) {
            issues.push(issue(format!("{path}.pcurve"), problem));
        }
    } else {
        check_index(u.edge, ecount, path, "edge", issues);
    }
}

fn validate_face_cos(
    i: usize,
    f: &crate::feature::non_parametric_base::BrepFaceModel,
    issues: &mut Vec<BrepDefinitionIssue>,
) {
    if !f.curves_on_surface.is_empty() && f.surface.kind != "bspline" {
        issues.push(issue(
            format!("faces[{i}].curvesOnSurface"),
            "curvesOnSurface is only valid on bspline faces",
        ));
        return;
    }
    for (ci, cos) in f.curves_on_surface.iter().enumerate() {
        let path = format!("faces[{i}].curvesOnSurface[{ci}]");
        if let Err(problem) = validate_bspline_curve2d(cos, &path) {
            issues.push(issue(path, problem));
        }
    }
}

fn validate_lumps(def: &BrepBodyModel, issues: &mut Vec<BrepDefinitionIssue>) {
    if def.lumps.is_empty() && def.faces.is_empty() && def.edges.is_empty() {
        issues.push(issue(
            "lumps",
            "definition contains no lumps, faces, or edges",
        ));
    }
    for (li, lump) in def.lumps.iter().enumerate() {
        validate_lump_shells(li, &lump.shells, def.faces.len(), issues);
        validate_lump_wires(li, &lump.wires, def.edges.len(), issues);
    }
}

fn validate_lump_shells(
    li: usize,
    shells: &[crate::feature::non_parametric_base::BrepShellModel],
    fcount: usize,
    issues: &mut Vec<BrepDefinitionIssue>,
) {
    for (si, sh) in shells.iter().enumerate() {
        for (fi, &face_idx) in sh.faces.iter().enumerate() {
            let p = format!("lumps[{li}].shells[{si}].faces[{fi}]");
            check_index(face_idx, fcount, &p, "face", issues);
        }
    }
}

fn validate_lump_wires(
    li: usize,
    wires: &[crate::feature::non_parametric_base::BrepWireModel],
    ecount: usize,
    issues: &mut Vec<BrepDefinitionIssue>,
) {
    for (wi, wire) in wires.iter().enumerate() {
        for (ei, &edge_idx) in wire.edges.iter().enumerate() {
            let p = format!("lumps[{li}].wires[{wi}].edges[{ei}]");
            check_index(edge_idx, ecount, &p, "edge", issues);
        }
    }
}

fn validate_curve(idx: usize, c: &BrepCurveModel, issues: &mut Vec<BrepDefinitionIssue>) {
    match c.kind.as_str() {
        "lineSegment" => validate_line_segment(idx, c, issues),
        "polyline" => validate_polyline(idx, c, issues),
        "arc" => validate_arc(idx, c, issues),
        "bspline" => validate_curve_bspline(idx, c, issues),
        other => issues.push(issue(
            format!("edges[{idx}].curve.kind"),
            format!("unknown curve kind {other:?} (want lineSegment, arc, polyline or bspline)"),
        )),
    }
}

fn validate_line_segment(idx: usize, c: &BrepCurveModel, issues: &mut Vec<BrepDefinitionIssue>) {
    let pts = c.points.as_deref().unwrap_or(&[]);
    if pts.len() != 6 || pts.iter().any(|v| !v.is_finite()) {
        issues.push(issue(
            format!("edges[{idx}].curve"),
            "lineSegment requires 6 finite floats (two xyz endpoints)",
        ));
    }
}

fn validate_polyline(idx: usize, c: &BrepCurveModel, issues: &mut Vec<BrepDefinitionIssue>) {
    let pts = c.points.as_deref().unwrap_or(&[]);
    if pts.len() < 6 || !pts.len().is_multiple_of(3) || pts.iter().any(|v| !v.is_finite()) {
        issues.push(issue(
            format!("edges[{idx}].curve"),
            "polyline requires >= 2 xyz triplets",
        ));
    }
}

fn validate_arc(idx: usize, c: &BrepCurveModel, issues: &mut Vec<BrepDefinitionIssue>) {
    let ok = valid_xyz(c.center.as_deref())
        && valid_xyz(c.normal.as_deref())
        && valid_xyz(c.ref_dir.as_deref())
        && c.radius.is_finite()
        && c.radius > 0.0
        && c.sweep_angle.is_finite()
        && c.sweep_angle.abs() > SINGULARITY_TOL;
    if !ok {
        let msg =
            "arc requires finite center, normal, refDir, positive radius, and nonzero sweepAngle";
        issues.push(issue(format!("edges[{idx}].curve"), msg));
    }
}

fn validate_curve_bspline(idx: usize, c: &BrepCurveModel, issues: &mut Vec<BrepDefinitionIssue>) {
    let path = format!("edges[{idx}].curve.bspline");
    match &c.bspline {
        Some(b) => {
            if let Err(problem) = validate_bspline_curve(b, &path) {
                issues.push(issue(path, problem));
            }
        }
        None => issues.push(issue(path, "bspline curve kind requires a bspline payload")),
    }
}

fn validate_surface(idx: usize, s: &BrepSurfaceModel, issues: &mut Vec<BrepDefinitionIssue>) {
    let path = format!("faces[{idx}].surface");
    match s.kind.as_str() {
        "plane" if !valid_xyz(s.origin.as_deref()) || !valid_xyz(s.normal.as_deref()) => {
            issues.push(issue(path, "plane requires finite origin and normal"));
        }
        "cylinder" => validate_cylinder(&path, s, issues),
        "cone" => validate_cone(&path, s, issues),
        "sphere" => validate_sphere(&path, s, issues),
        "torus" => validate_torus(&path, s, issues),
        "bspline" => validate_surface_bspline(idx, s, issues),
        "plane" => {}
        other => issues.push(issue(
            format!("{path}.kind"),
            format!("unknown surface kind {other:?}"),
        )),
    }
}

fn validate_cylinder(path: &str, s: &BrepSurfaceModel, issues: &mut Vec<BrepDefinitionIssue>) {
    if !valid_xyz(s.origin.as_deref())
        || !valid_xyz(s.axis.as_deref())
        || !s.radius.is_finite()
        || s.radius <= 0.0
    {
        issues.push(issue(
            path,
            "cylinder requires finite origin, axis, and positive radius",
        ));
    }
}

fn validate_cone(path: &str, s: &BrepSurfaceModel, issues: &mut Vec<BrepDefinitionIssue>) {
    let ok = valid_xyz(s.origin.as_deref())
        && valid_xyz(s.axis.as_deref())
        && (SINGULARITY_TOL..FRAC_PI_2).contains(&s.half_angle.abs());
    if !ok {
        let msg = "cone requires finite origin, axis, and a halfAngle in (-π/2, π/2) that is not 0; a negative halfAngle becomes smaller along the axis";
        issues.push(issue(path, msg));
    }
}

fn validate_sphere(path: &str, s: &BrepSurfaceModel, issues: &mut Vec<BrepDefinitionIssue>) {
    if !valid_xyz(s.origin.as_deref()) || !s.radius.is_finite() || s.radius <= 0.0 {
        issues.push(issue(
            path,
            "sphere requires finite origin and positive radius",
        ));
    }
}

fn validate_torus(path: &str, s: &BrepSurfaceModel, issues: &mut Vec<BrepDefinitionIssue>) {
    let ok = valid_xyz(s.origin.as_deref())
        && valid_xyz(s.axis.as_deref())
        && s.major_radius.is_finite()
        && s.major_radius > 0.0
        && s.minor_radius.is_finite()
        && s.minor_radius > 0.0;
    if !ok {
        issues.push(issue(
            path,
            "torus requires finite origin, axis, positive majorRadius and minorRadius",
        ));
    }
}

fn validate_surface_bspline(
    idx: usize,
    s: &BrepSurfaceModel,
    issues: &mut Vec<BrepDefinitionIssue>,
) {
    let path = format!("faces[{idx}].surface.bspline");
    match &s.bspline {
        Some(b) => {
            if let Err(problem) = validate_bspline_surface(b, &path) {
                issues.push(issue(path, problem));
            }
        }
        None => issues.push(issue(
            path,
            "bspline surface kind requires a bspline payload",
        )),
    }
}

fn valid_xyz(values: Option<&[f64]>) -> bool {
    matches!(values, Some(slice) if slice.len() == 3 && slice.iter().all(|v| v.is_finite()))
}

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
    let vertices = &def.vertices;
    let edges = &def.edges;
    let faces = &def.faces;
    let lumps = &def.lumps;

    for (i, v) in vertices.iter().enumerate() {
        if !valid_xyz(Some(&v.position)) {
            issues.push(issue(
                format!("vertices[{i}]"),
                "position must have 3 finite coordinates",
            ));
        }
    }
    for (i, e) in edges.iter().enumerate() {
        if !vertices.is_empty() || e.curve.kind != "bspline" {
            if e.start_vertex < 0 || (e.start_vertex as usize) >= vertices.len() {
                issues.push(issue(
                    format!("edges[{i}].startVertex"),
                    format!(
                        "vertex index {} out of range 0..{}",
                        e.start_vertex,
                        vertices.len()
                    ),
                ));
            }
            if e.end_vertex < 0 || (e.end_vertex as usize) >= vertices.len() {
                issues.push(issue(
                    format!("edges[{i}].endVertex"),
                    format!(
                        "vertex index {} out of range 0..{}",
                        e.end_vertex,
                        vertices.len()
                    ),
                ));
            }
        }
        validate_curve(i, &e.curve, &mut issues);
    }
    for (i, f) in faces.iter().enumerate() {
        validate_surface(i, &f.surface, &mut issues);
        if f.loops.is_empty() && f.surface.kind != "bspline" {
            issues.push(issue(
                format!("faces[{i}].loops"),
                "face must have at least one loop (empty loops allowed only for bspline surfaces)",
            ));
        }
        for (li, lp) in f.loops.iter().enumerate() {
            if lp.uses.is_empty() {
                issues.push(issue(
                    format!("faces[{i}].loops[{li}]"),
                    "loop must have at least one edge use",
                ));
            }
            for (ui, u) in lp.uses.iter().enumerate() {
                let path = format!("faces[{i}].loops[{li}].uses[{ui}]");
                if let Some(pcurve) = &u.pcurve {
                    if let Err(problem) = validate_bspline_curve2d(pcurve, &path) {
                        issues.push(issue(format!("{path}.pcurve"), problem));
                    }
                } else if u.edge < 0 || (u.edge as usize) >= edges.len() {
                    issues.push(issue(
                        path,
                        format!("edge index {} out of range 0..{}", u.edge, edges.len()),
                    ));
                }
            }
        }
        if !f.curves_on_surface.is_empty() && f.surface.kind != "bspline" {
            issues.push(issue(
                format!("faces[{i}].curvesOnSurface"),
                "curvesOnSurface is only valid on bspline faces",
            ));
        } else {
            for (ci, cos) in f.curves_on_surface.iter().enumerate() {
                let path = format!("faces[{i}].curvesOnSurface[{ci}]");
                if let Err(problem) = validate_bspline_curve2d(cos, &path) {
                    issues.push(issue(path, problem));
                }
            }
        }
    }
    if lumps.is_empty() && faces.is_empty() && edges.is_empty() {
        issues.push(issue(
            "lumps",
            "definition contains no lumps, faces, or edges",
        ));
    }
    for (li, lump) in lumps.iter().enumerate() {
        for (si, sh) in lump.shells.iter().enumerate() {
            for (fi, &face_idx) in sh.faces.iter().enumerate() {
                if face_idx < 0 || (face_idx as usize) >= faces.len() {
                    issues.push(issue(
                        format!("lumps[{li}].shells[{si}].faces[{fi}]"),
                        format!("face index {face_idx} out of range 0..{}", faces.len()),
                    ));
                }
            }
        }
        for (wi, wire) in lump.wires.iter().enumerate() {
            for (ei, &edge_idx) in wire.edges.iter().enumerate() {
                if edge_idx < 0 || (edge_idx as usize) >= edges.len() {
                    issues.push(issue(
                        format!("lumps[{li}].wires[{wi}].edges[{ei}]"),
                        format!("edge index {edge_idx} out of range 0..{}", edges.len()),
                    ));
                }
            }
        }
    }
    issues
}

fn validate_curve(idx: usize, c: &BrepCurveModel, issues: &mut Vec<BrepDefinitionIssue>) {
    match c.kind.as_str() {
        "lineSegment" => {
            let pts = c.points.as_deref().unwrap_or(&[]);
            if pts.len() != 6 || pts.iter().any(|v| !v.is_finite()) {
                issues.push(issue(
                    format!("edges[{idx}].curve"),
                    "lineSegment requires 6 finite floats (two xyz endpoints)",
                ));
            }
        }
        "polyline" => {
            let pts = c.points.as_deref().unwrap_or(&[]);
            if pts.len() < 6 || !pts.len().is_multiple_of(3) || pts.iter().any(|v| !v.is_finite()) {
                issues.push(issue(
                    format!("edges[{idx}].curve"),
                    "polyline requires >= 2 xyz triplets",
                ));
            }
        }
        "arc" => {
            if !valid_xyz(c.center.as_deref())
                || !valid_xyz(c.normal.as_deref())
                || !valid_xyz(c.ref_dir.as_deref())
                || !c.radius.is_finite()
                || c.radius <= 0.0
                || !c.sweep_angle.is_finite()
                || c.sweep_angle.abs() <= crate::tolerances::SINGULARITY_TOL
            {
                issues.push(issue(
                    format!("edges[{idx}].curve"),
                    "arc requires finite center, normal, refDir, positive radius, and nonzero sweepAngle",
                ));
            }
        }
        "bspline" => {
            let path = format!("edges[{idx}].curve.bspline");
            match &c.bspline {
                Some(bspline) => {
                    if let Err(problem) = validate_bspline_curve(bspline, &path) {
                        issues.push(issue(path, problem));
                    }
                }
                None => issues.push(issue(path, "bspline curve kind requires a bspline payload")),
            }
        }
        other => issues.push(issue(
            format!("edges[{idx}].curve.kind"),
            format!("unknown curve kind {other:?} (want lineSegment, arc, polyline or bspline)"),
        )),
    }
}

fn validate_surface(idx: usize, s: &BrepSurfaceModel, issues: &mut Vec<BrepDefinitionIssue>) {
    match s.kind.as_str() {
        "plane" => {
            if !valid_xyz(s.origin.as_deref()) || !valid_xyz(s.normal.as_deref()) {
                issues.push(issue(
                    format!("faces[{idx}].surface"),
                    "plane requires finite origin and normal",
                ));
            }
        }
        "cylinder" => {
            if !valid_xyz(s.origin.as_deref())
                || !valid_xyz(s.axis.as_deref())
                || !s.radius.is_finite()
                || s.radius <= 0.0
            {
                issues.push(issue(
                    format!("faces[{idx}].surface"),
                    "cylinder requires finite origin, axis, and positive radius",
                ));
            }
        }
        "cone" => {
            if !valid_xyz(s.origin.as_deref())
                || !valid_xyz(s.axis.as_deref())
                || !(SINGULARITY_TOL..FRAC_PI_2).contains(&s.half_angle.abs())
            {
                issues.push(issue(
                    format!("faces[{idx}].surface"),
                    "cone requires finite origin, axis, and a halfAngle in (-π/2, π/2) that is not 0; a negative halfAngle becomes smaller along the axis",
                ));
            }
        }
        "sphere" => {
            if !valid_xyz(s.origin.as_deref()) || !s.radius.is_finite() || s.radius <= 0.0 {
                issues.push(issue(
                    format!("faces[{idx}].surface"),
                    "sphere requires finite origin and positive radius",
                ));
            }
        }
        "torus" => {
            if !valid_xyz(s.origin.as_deref())
                || !valid_xyz(s.axis.as_deref())
                || !s.major_radius.is_finite()
                || s.major_radius <= 0.0
                || !s.minor_radius.is_finite()
                || s.minor_radius <= 0.0
            {
                issues.push(issue(
                    format!("faces[{idx}].surface"),
                    "torus requires finite origin, axis, positive majorRadius and minorRadius",
                ));
            }
        }
        "bspline" => {
            let path = format!("faces[{idx}].surface.bspline");
            match &s.bspline {
                Some(bspline) => {
                    if let Err(problem) = validate_bspline_surface(bspline, &path) {
                        issues.push(issue(path, problem));
                    }
                }
                None => issues.push(issue(
                    path,
                    "bspline surface kind requires a bspline payload",
                )),
            }
        }
        other => issues.push(issue(
            format!("faces[{idx}].surface.kind"),
            format!("unknown surface kind {other:?}"),
        )),
    }
}

fn valid_xyz(values: Option<&[f64]>) -> bool {
    matches!(values, Some(slice) if slice.len() == 3 && slice.iter().all(|v| v.is_finite()))
}

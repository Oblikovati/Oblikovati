// SPDX-License-Identifier: GPL-2.0-only
//! Validation for bottom-up `BrepBodyDefinition` graphs (#4217).
use oblikovati_api::types::{
    BrepBodyDefinition, BrepCurveDef, BrepDefinitionIssue, BrepSurfaceDef,
};

fn issue(path: impl Into<String>, problem: impl Into<String>) -> BrepDefinitionIssue {
    BrepDefinitionIssue {
        path: path.into(),
        problem: problem.into(),
    }
}

pub(crate) fn validate_definition(def: &BrepBodyDefinition) -> Vec<BrepDefinitionIssue> {
    let mut issues = Vec::new();
    let vertices = def.vertices.as_deref().unwrap_or(&[]);
    let edges = def.edges.as_deref().unwrap_or(&[]);
    let faces = def.faces.as_deref().unwrap_or(&[]);
    let lumps = def.lumps.as_deref().unwrap_or(&[]);

    for (i, v) in vertices.iter().enumerate() {
        if !valid_xyz(v.position.as_deref()) {
            issues.push(issue(
                format!("vertices[{i}]"),
                "position must have 3 finite coordinates",
            ));
        }
    }
    for (i, e) in edges.iter().enumerate() {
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
        validate_curve(i, &e.curve, &mut issues);
    }
    for (i, f) in faces.iter().enumerate() {
        validate_surface(i, &f.surface, &mut issues);
        let loops = f.loops.as_deref().unwrap_or(&[]);
        if loops.is_empty() {
            issues.push(issue(
                format!("faces[{i}].loops"),
                "face must have at least one loop",
            ));
        }
        for (li, lp) in loops.iter().enumerate() {
            let uses = lp.uses.as_deref().unwrap_or(&[]);
            if uses.is_empty() {
                issues.push(issue(
                    format!("faces[{i}].loops[{li}]"),
                    "loop must have at least one edge use",
                ));
            }
            for (ui, u) in uses.iter().enumerate() {
                if u.edge < 0 || (u.edge as usize) >= edges.len() {
                    issues.push(issue(
                        format!("faces[{i}].loops[{li}].uses[{ui}]"),
                        format!("edge index {} out of range 0..{}", u.edge, edges.len()),
                    ));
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
        for (si, sh) in lump.shells.as_deref().unwrap_or(&[]).iter().enumerate() {
            for (fi, &face_idx) in sh.faces.as_deref().unwrap_or(&[]).iter().enumerate() {
                if face_idx < 0 || (face_idx as usize) >= faces.len() {
                    issues.push(issue(
                        format!("lumps[{li}].shells[{si}].faces[{fi}]"),
                        format!("face index {face_idx} out of range 0..{}", faces.len()),
                    ));
                }
            }
        }
        for (wi, wire) in lump.wires.as_deref().unwrap_or(&[]).iter().enumerate() {
            for (ei, &edge_idx) in wire.edges.as_deref().unwrap_or(&[]).iter().enumerate() {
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

fn validate_curve(idx: usize, c: &BrepCurveDef, issues: &mut Vec<BrepDefinitionIssue>) {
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
                || c.sweep_angle.abs() <= 1e-12
            {
                issues.push(issue(
                    format!("edges[{idx}].curve"),
                    "arc requires finite center, normal, refDir, positive radius, and nonzero sweepAngle",
                ));
            }
        }
        other => issues.push(issue(
            format!("edges[{idx}].curve.kind"),
            format!("unknown curve kind {other:?} (want lineSegment, arc or polyline)"),
        )),
    }
}

fn validate_surface(idx: usize, s: &BrepSurfaceDef, issues: &mut Vec<BrepDefinitionIssue>) {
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
                || !s.half_angle.is_finite()
                || s.half_angle <= 0.0
            {
                issues.push(issue(
                    format!("faces[{idx}].surface"),
                    "cone requires finite origin, axis, and positive halfAngle",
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
        other => issues.push(issue(
            format!("faces[{idx}].surface.kind"),
            format!("unknown surface kind {other:?}"),
        )),
    }
}

fn valid_xyz(values: Option<&[f64]>) -> bool {
    matches!(values, Some(slice) if slice.len() == 3 && slice.iter().all(|v| v.is_finite()))
}

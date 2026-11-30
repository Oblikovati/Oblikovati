// SPDX-License-Identifier: GPL-2.0-only
//! Closed-profile 2D section properties (`sketch.regionProperties`) and shared polygon integrator.
use super::*;
use oblikovati_model::sketch::{Sketch2D, SketchEntityId};
use std::collections::{BTreeMap, BTreeSet};

pub(crate) fn parse_accuracy(spelling: &str) -> Result<(&'static str, usize), Error> {
    match spelling {
        "" | "high" => Ok(("high", 64)),
        "low" => Ok(("low", 16)),
        "medium" => Ok(("medium", 32)),
        "veryHigh" => Ok(("veryHigh", 128)),
        other => Err(Error(format!(
            "unknown accuracy {other:?} (want low|medium|high|veryHigh)"
        ))),
    }
}

pub(super) fn query<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &FileWorkspace<O, W, F>,
    request: RegionPropertiesArgs,
) -> Result<Vec<u8>, Error> {
    let (document, sketch) = active_sketch(files, request.sketch_index)?;
    let (accuracy_label, segments) = parse_accuracy(&request.accuracy)?;
    let session = files.workspace().session(document).map_err(api_error)?;
    let placed = session.snapshot().sketches.get(sketch).map_err(api_error)?;
    let loops = extract_closed_loops(placed.geometry(), segments);
    let idx = usize::try_from(request.profile_index).ok();
    let ring = idx.and_then(|i| loops.get(i)).ok_or_else(|| {
        Error(format!(
            "profile index {} out of range (sketch has {} profiles)",
            request.profile_index,
            loops.len()
        ))
    })?;
    encode(&compute_polygon_region_properties(ring, accuracy_label)?)
}

fn extract_closed_loops(geometry: &Sketch2D, segments: usize) -> Vec<Vec<[f64; 2]>> {
    let mut loops = Vec::new();
    let pts: BTreeMap<SketchEntityId, [f64; 2]> = geometry
        .points()
        .iter()
        .map(|p| (p.id, p.position))
        .collect();

    // Standalone closed circles
    for circle in geometry.circles() {
        if geometry.is_construction(circle.id).unwrap_or(false) {
            continue;
        }
        if let Some(&center) = pts.get(&circle.center) {
            let mut ring = Vec::with_capacity(segments);
            for i in 0..segments {
                let theta = std::f64::consts::TAU * (i as f64) / (segments as f64);
                ring.push([
                    center[0] + circle.radius * theta.cos(),
                    center[1] + circle.radius * theta.sin(),
                ]);
            }
            loops.push(ring);
        }
    }

    // Standalone closed ellipses
    for ellipse in geometry.ellipses() {
        if geometry.is_construction(ellipse.id()).unwrap_or(false) {
            continue;
        }
        if let Some(&center) = pts.get(&ellipse.center()) {
            let angle = ellipse.orientation();
            let [major_radius, minor_radius] = ellipse.radii();
            let (ca, sa) = (angle.cos(), angle.sin());
            let mut ring = Vec::with_capacity(segments);
            for i in 0..segments {
                let theta = std::f64::consts::TAU * (i as f64) / (segments as f64);
                let lx = major_radius * theta.cos();
                let ly = minor_radius * theta.sin();
                ring.push([center[0] + lx * ca - ly * sa, center[1] + lx * sa + ly * ca]);
            }
            loops.push(ring);
        }
    }

    // Closed chains of lines and arcs
    type LoopAdjacency = BTreeMap<SketchEntityId, Vec<(SketchEntityId, Vec<[f64; 2]>)>>;
    let mut adj: LoopAdjacency = BTreeMap::new();
    for line in geometry.lines() {
        if geometry.is_construction(line.id).unwrap_or(false) {
            continue;
        }
        let [start, end] = line.endpoints;
        if let (Some(&a), Some(&b)) = (pts.get(&start), pts.get(&end)) {
            adj.entry(start).or_default().push((end, vec![a]));
            adj.entry(end).or_default().push((start, vec![b]));
        }
    }
    for arc in geometry.arcs() {
        if geometry.is_construction(arc.id).unwrap_or(false) {
            continue;
        }
        if let (Some(&c), Some(&s), Some(&e)) =
            (pts.get(&arc.center), pts.get(&arc.start), pts.get(&arc.end))
        {
            let r = ((s[0] - c[0]).hypot(s[1] - c[1])).max(1e-12);
            let a0 = (s[1] - c[1]).atan2(s[0] - c[0]);
            let a1 = (e[1] - c[1]).atan2(e[0] - c[0]);
            let mut sweep = a1 - a0;
            if sweep <= 0.0 {
                sweep += std::f64::consts::TAU;
            }
            let steps = ((sweep / std::f64::consts::TAU * segments as f64).ceil() as usize).max(4);
            let mut fwd = Vec::with_capacity(steps);
            for i in 0..steps {
                let t = a0 + sweep * (i as f64) / (steps as f64);
                fwd.push([c[0] + r * t.cos(), c[1] + r * t.sin()]);
            }
            let mut rev = Vec::with_capacity(steps);
            for i in 0..steps {
                let t = a0 + sweep * ((steps - i) as f64) / (steps as f64);
                rev.push([c[0] + r * t.cos(), c[1] + r * t.sin()]);
            }
            adj.entry(arc.start).or_default().push((arc.end, fwd));
            adj.entry(arc.end).or_default().push((arc.start, rev));
        }
    }

    let mut visited = BTreeSet::new();
    for &start in adj.keys() {
        if visited.contains(&start) {
            continue;
        }
        let mut ring = Vec::new();
        let mut curr = start;
        let mut prev: Option<SketchEntityId> = None;
        let mut closed = false;
        while visited.insert(curr) {
            let Some(neighbors) = adj.get(&curr) else {
                break;
            };
            let next = neighbors
                .iter()
                .find(|(id, _)| Some(*id) != prev && (!visited.contains(id) || *id == start));
            let Some((next_id, seg_pts)) = next else {
                break;
            };
            ring.extend_from_slice(seg_pts);
            if *next_id == start && ring.len() >= 3 {
                closed = true;
                break;
            }
            prev = Some(curr);
            curr = *next_id;
        }
        if closed && ring.len() >= 3 {
            loops.push(ring);
        }
    }
    loops
}

/// Compute 2D Green's-theorem section properties for a closed polygon ring.
pub(crate) fn compute_polygon_region_properties(
    ring: &[[f64; 2]],
    accuracy: &str,
) -> Result<RegionPropertiesResult, Error> {
    if ring.len() < 3 {
        return Err(Error(
            "region properties: closed profile requires at least 3 vertices".into(),
        ));
    }
    let mut signed_area2 = 0.0_f64;
    let mut perimeter = 0.0_f64;
    let mut cx_acc = 0.0_f64;
    let mut cy_acc = 0.0_f64;
    let mut ixx0 = 0.0_f64;
    let mut iyy0 = 0.0_f64;
    let mut ixy0 = 0.0_f64;
    let n = ring.len();
    for i in 0..n {
        let [x0, y0] = ring[i];
        let [x1, y1] = ring[(i + 1) % n];
        let cross = x0 * y1 - x1 * y0;
        signed_area2 += cross;
        perimeter += (x1 - x0).hypot(y1 - y0);
        cx_acc += (x0 + x1) * cross;
        cy_acc += (y0 + y1) * cross;
        ixx0 += (y0 * y0 + y0 * y1 + y1 * y1) * cross;
        iyy0 += (x0 * x0 + x0 * x1 + x1 * x1) * cross;
        ixy0 += (x0 * y1 + 2.0 * x0 * y0 + 2.0 * x1 * y1 + x1 * y0) * cross;
    }
    let area = 0.5 * signed_area2.abs();
    if area <= 1e-15 {
        return Err(Error("region properties: profile has zero area".into()));
    }
    let sign = if signed_area2 >= 0.0 { 1.0 } else { -1.0 };
    let cx = cx_acc / (3.0 * signed_area2);
    let cy = cy_acc / (3.0 * signed_area2);
    // Parallel-axis theorem to centroid
    let ixx = (sign * ixx0 / 12.0) - area * cy * cy;
    let iyy = (sign * iyy0 / 12.0) - area * cx * cx;
    let ixy = (sign * ixy0 / 24.0) - area * cx * cy;

    let avg = 0.5 * (ixx + iyy);
    let diff = 0.5 * (ixx - iyy);
    let radius = diff.hypot(ixy);
    let i1 = avg + radius;
    let i2 = (avg - radius).max(0.0);
    let theta = 0.5 * (-2.0 * ixy).atan2(ixx - iyy);
    let (ct, st) = (theta.cos(), theta.sin());

    Ok(RegionPropertiesResult {
        area,
        perimeter,
        centroid: Some(vec![cx, cy]),
        moments_of_inertia: Some(vec![ixx, iyy, ixy]),
        principal_moments: Some(vec![i1, i2]),
        rotation_angle: theta,
        principal_axes: Some(vec![Some(vec![ct, st]), Some(vec![-st, ct])]),
        accuracy: accuracy.into(),
    })
}

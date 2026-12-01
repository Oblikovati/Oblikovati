// SPDX-License-Identifier: GPL-2.0-only
//! Closed-profile 3D planar section properties (`sketch3d.regionProperties`).
use super::*;
use crate::sketches::region_properties::{compute_polygon_region_properties, parse_accuracy};
use oblikovati_model::{sketch::SketchEntityId, spatial_sketch::SpatialSketch};
use std::collections::{BTreeMap, BTreeSet};

pub(super) fn query<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &FileWorkspace<O, W, F>,
    request: RegionPropertiesArgs,
) -> Result<Vec<u8>, Error> {
    let document = active_host(files)?;
    let (accuracy_label, _) = parse_accuracy(&request.accuracy)?;
    let snapshot = files
        .workspace()
        .session(document)
        .map_err(api_error)?
        .snapshot();
    let sketch = spatial_at(snapshot, request.sketch_index)?;
    let loops = extract_planar_2d_rings(sketch);
    let idx = usize::try_from(request.profile_index).ok();
    let ring = idx.and_then(|i| loops.get(i)).ok_or_else(|| {
        Error(format!(
            "profile index {} out of range (3D sketch has {} profiles)",
            request.profile_index,
            loops.len()
        ))
    })?;
    encode(&compute_polygon_region_properties(ring, accuracy_label)?)
}

fn quantize3(p: [f64; 3]) -> [i64; 3] {
    [
        (p[0] * 1e6).round() as i64,
        (p[1] * 1e6).round() as i64,
        (p[2] * 1e6).round() as i64,
    ]
}

fn extract_planar_2d_rings(sketch: &SpatialSketch) -> Vec<Vec<[f64; 2]>> {
    let pts: BTreeMap<SketchEntityId, [f64; 3]> =
        sketch.points().iter().map(|p| (p.id, p.position)).collect();
    let mut key_pos: BTreeMap<[i64; 3], [f64; 3]> = BTreeMap::new();
    let mut adj: BTreeMap<[i64; 3], Vec<[i64; 3]>> = BTreeMap::new();
    for line in sketch.lines() {
        if !line.construction
            && let (Some(&pa), Some(&pb)) =
                (pts.get(&line.endpoints[0]), pts.get(&line.endpoints[1]))
        {
            let ka = quantize3(pa);
            let kb = quantize3(pb);
            if ka != kb {
                key_pos.entry(ka).or_insert(pa);
                key_pos.entry(kb).or_insert(pb);
                adj.entry(ka).or_default().push(kb);
                adj.entry(kb).or_default().push(ka);
            }
        }
    }
    let mut visited = BTreeSet::new();
    let mut out = Vec::new();
    for &start in adj.keys() {
        if visited.contains(&start) {
            continue;
        }
        let mut ring3 = Vec::new();
        let mut curr = start;
        let mut prev = None;
        let mut closed = false;
        while visited.insert(curr) {
            if let Some(&pos) = key_pos.get(&curr) {
                ring3.push(pos);
            }
            let Some(nbrs) = adj.get(&curr) else { break };
            let next = nbrs
                .iter()
                .copied()
                .find(|&id| Some(id) != prev && (!visited.contains(&id) || id == start));
            let Some(next_id) = next else { break };
            if next_id == start && ring3.len() >= 3 {
                closed = true;
                break;
            }
            prev = Some(curr);
            curr = next_id;
        }
        if closed && ring3.len() >= 3 {
            let origin = ring3[0];
            let e1 = [
                ring3[1][0] - origin[0],
                ring3[1][1] - origin[1],
                ring3[1][2] - origin[2],
            ];
            let e1_len = (e1[0] * e1[0] + e1[1] * e1[1] + e1[2] * e1[2]).sqrt();
            if e1_len < 1e-12 {
                continue;
            }
            let u = [e1[0] / e1_len, e1[1] / e1_len, e1[2] / e1_len];
            let mut normal = [0.0; 3];
            for p in &ring3[2..] {
                let e2 = [p[0] - origin[0], p[1] - origin[1], p[2] - origin[2]];
                let c = [
                    u[1] * e2[2] - u[2] * e2[1],
                    u[2] * e2[0] - u[0] * e2[2],
                    u[0] * e2[1] - u[1] * e2[0],
                ];
                let cl = (c[0] * c[0] + c[1] * c[1] + c[2] * c[2]).sqrt();
                if cl > 1e-9 {
                    normal = [c[0] / cl, c[1] / cl, c[2] / cl];
                    break;
                }
            }
            let v = [
                normal[1] * u[2] - normal[2] * u[1],
                normal[2] * u[0] - normal[0] * u[2],
                normal[0] * u[1] - normal[1] * u[0],
            ];
            let ring2 = ring3
                .iter()
                .map(|p| {
                    let d = [p[0] - origin[0], p[1] - origin[1], p[2] - origin[2]];
                    [
                        d[0] * u[0] + d[1] * u[1] + d[2] * u[2],
                        d[0] * v[0] + d[1] * v[1] + d[2] * v[2],
                    ]
                })
                .collect();
            out.push(ring2);
        }
    }
    out
}

// SPDX-License-Identifier: GPL-2.0-only
//! Deterministic connected path-chain extraction for 2D and 3D sweep sketches (#4357).
use super::SketchSweepError;
use crate::{
    document_sketch::{DocumentSketchId, PlacedSketch},
    feature::sketch_prism::SketchDirectedCurve,
    history::DocumentSnapshot,
    sketch::{OwnedSketchGeometry, Sketch2D, SketchEntityId},
    spatial_sketch::SpatialSketch,
};

struct OpenCurve {
    id: SketchEntityId,
    start: [f64; 3],
    end: [f64; 3],
}

/// Extract deterministic connected curve chains from a 2D sketch for Sweep paths.
///
/// # Example
/// ```ignore
/// # use oblikovati_part::feature::sketch_sweep::planar_sweep_paths;
/// # use oblikovati_sketch::Sketch2D;
/// # fn chains(sketch: &Sketch2D) { let _ = planar_sweep_paths(sketch); }
/// ```
pub fn planar_sweep_paths(sketch: &Sketch2D) -> Vec<Vec<SketchDirectedCurve>> {
    let mut standalone = Vec::new();
    let mut open = Vec::new();
    collect_planar_curves(sketch, &mut standalone, &mut open);
    combine_chains(standalone, build_open_chains(open))
}

/// Extract deterministic connected curve chains from a 3D spatial sketch for Sweep paths.
///
/// # Example
/// ```ignore
/// let chains = spatial_sweep_paths(spatial);
/// ```ignore
pub fn spatial_sweep_paths(spatial: &SpatialSketch) -> Vec<Vec<SketchDirectedCurve>> {
    let mut standalone = Vec::new();
    let mut open = Vec::new();
    collect_spatial_curves(spatial, &mut standalone, &mut open);
    combine_chains(standalone, build_open_chains(open))
}

/// Resolve `(path_sketch_index, path_index)` across planar and 3D sketches into a directed path.
///
/// # Example
/// ```ignore
/// let (sketch_id, path) = resolve_sweep_path_by_index(snapshot, 1, 0)?;
/// ```ignore
pub fn resolve_sweep_path_by_index(
    snapshot: &DocumentSnapshot,
    path_sketch_index: i64,
    path_index: i64,
) -> Result<(DocumentSketchId, Vec<SketchDirectedCurve>), SketchSweepError> {
    match path_sketch(snapshot, path_sketch_index)? {
        PathSketch::Planar(sketch) => {
            let chains = planar_sweep_paths(sketch.geometry());
            select_chain(sketch.id(), chains, path_index, "planar")
        }
        PathSketch::Spatial(sketch) => {
            select_chain(sketch.id(), spatial_sweep_paths(sketch), path_index, "3D")
        }
    }
}

enum PathSketch<'a> {
    Planar(&'a PlacedSketch),
    Spatial(&'a SpatialSketch),
}

/// Find a 2D or 3D sketch by its saved ID, or else by its position; 3D sketches come last.
fn path_sketch(
    snapshot: &DocumentSnapshot,
    index: i64,
) -> Result<PathSketch<'_>, SketchSweepError> {
    let planar = snapshot.sketches.sketches().iter();
    let spatial = snapshot.sketches.spatial_sketches().iter();
    let planar = planar.map(|sketch| (sketch.id(), PathSketch::Planar(sketch)));
    let spatial = spatial.map(|sketch| (sketch.id(), PathSketch::Spatial(sketch)));
    let mut all: Vec<_> = planar.chain(spatial).collect();
    let saved = all
        .iter()
        .position(|(id, _)| i64::try_from(id.0) == Ok(index));
    let position = saved.or_else(|| usize::try_from(index).ok());
    if let Some(position) = position.filter(|position| *position < all.len()) {
        return Ok(all.swap_remove(position).1);
    }
    let known: Vec<_> = all.iter().map(|(id, _)| id.0).collect();
    Err(SketchSweepError::Definition(format!(
        "pathSketchIndex {index}: expected one of {known:?} or a position below {}",
        all.len()
    )))
}

fn select_chain(
    owner: DocumentSketchId,
    chains: Vec<Vec<SketchDirectedCurve>>,
    path_index: i64,
    kind: &str,
) -> Result<(DocumentSketchId, Vec<SketchDirectedCurve>), SketchSweepError> {
    let count = chains.len();
    let chain = usize::try_from(path_index)
        .ok()
        .and_then(|i| chains.into_iter().nth(i))
        .ok_or_else(|| {
            SketchSweepError::Definition(format!(
                "sweep {kind} path index {path_index}: expected an index in 0..{count}"
            ))
        })?;
    Ok((owner, chain))
}

fn collect_planar_curves(
    sketch: &Sketch2D,
    standalone: &mut Vec<Vec<SketchDirectedCurve>>,
    open: &mut Vec<OpenCurve>,
) {
    let index = sketch.read_index();
    let mut ids: Vec<SketchEntityId> = index.entity_ids().to_vec();
    ids.sort_by_key(|id| id.0);
    for id in ids {
        if index.is_construction(id).unwrap_or(true) {
            continue;
        }
        if let Ok(entity) = index.entity(id) {
            classify_planar_entity(sketch, id, entity, standalone, open);
        }
    }
}

fn classify_planar_entity(
    sketch: &Sketch2D,
    id: SketchEntityId,
    entity: OwnedSketchGeometry<'_>,
    standalone: &mut Vec<Vec<SketchDirectedCurve>>,
    open: &mut Vec<OpenCurve>,
) {
    use OwnedSketchGeometry as G;
    match entity {
        G::Line(l) => push_planar_open(sketch, id, l.endpoints[0], l.endpoints[1], open),
        G::Arc(a) => push_planar_open(sketch, id, a.start, a.end, open),
        G::Spline(s) => {
            classify_planar_spline(sketch, id, s.points(), s.closed(), standalone, open)
        }
        G::Circle(_) | G::Ellipse(_) => standalone.push(vec![directed(id, false)]),
        _ => {}
    }
}

fn classify_planar_spline(
    sketch: &Sketch2D,
    id: SketchEntityId,
    points: &[SketchEntityId],
    closed: bool,
    standalone: &mut Vec<Vec<SketchDirectedCurve>>,
    open: &mut Vec<OpenCurve>,
) {
    if closed {
        standalone.push(vec![directed(id, false)]);
        return;
    }
    if let (Some(&first), Some(&last)) = (points.first(), points.last()) {
        push_planar_open(sketch, id, first, last, open);
    }
}

fn push_planar_open(
    sketch: &Sketch2D,
    id: SketchEntityId,
    start_id: SketchEntityId,
    end_id: SketchEntityId,
    open: &mut Vec<OpenCurve>,
) {
    let (Ok(a), Ok(b)) = (sketch.point(start_id), sketch.point(end_id)) else {
        return;
    };
    open.push(OpenCurve {
        id,
        start: [a.position[0], a.position[1], 0.0],
        end: [b.position[0], b.position[1], 0.0],
    });
}

fn collect_spatial_curves(
    spatial: &SpatialSketch,
    standalone: &mut Vec<Vec<SketchDirectedCurve>>,
    open: &mut Vec<OpenCurve>,
) {
    for helix in spatial.helices().iter().filter(|h| !h.construction) {
        standalone.push(vec![directed(helix.id, false)]);
    }
    collect_spatial_analytic(spatial, open);
    collect_spatial_freeform(spatial, open);
    open.sort_by_key(|c| c.id.0);
}

fn collect_spatial_analytic(spatial: &SpatialSketch, open: &mut Vec<OpenCurve>) {
    for line in spatial.lines().iter().filter(|l| !l.construction) {
        if let Some((start, end)) = spatial.line_endpoints(line) {
            push_open(open, line.id, start, end);
        }
    }
    for arc in spatial.arcs().iter().filter(|a| !a.construction) {
        if let Some((_, start, end)) = spatial.arc_points(arc) {
            push_open(open, arc.id, start, end);
        }
    }
    collect_spatial_intersections(spatial, open);
}

fn collect_spatial_intersections(spatial: &SpatialSketch, open: &mut Vec<OpenCurve>) {
    for inter in spatial
        .intersection_curves()
        .iter()
        .filter(|c| !c.construction)
    {
        if let (Some(a), Some(b)) = (
            spatial.point(inter.endpoints[0]),
            spatial.point(inter.endpoints[1]),
        ) {
            push_open(open, inter.id, a.position, b.position);
        }
    }
}

fn push_open(open: &mut Vec<OpenCurve>, id: SketchEntityId, start: [f64; 3], end: [f64; 3]) {
    open.push(OpenCurve { id, start, end });
}

fn collect_spatial_freeform(spatial: &SpatialSketch, open: &mut Vec<OpenCurve>) {
    for spline in spatial.splines().iter().filter(|s| !s.construction) {
        if let Some(pts) = spatial.spline_control_positions(spline) {
            push_point_span(spline.id, &pts, open);
        }
    }
    for eq in spatial.equation_curves().iter().filter(|e| !e.construction) {
        if let (Some(a), Some(b)) = (spatial.point(eq.start_point), spatial.point(eq.end_point)) {
            open.push(OpenCurve {
                id: eq.id,
                start: a.position,
                end: b.position,
            });
        }
    }
    collect_spatial_derived(spatial, open);
}

fn collect_spatial_derived(spatial: &SpatialSketch, open: &mut Vec<OpenCurve>) {
    for inc in spatial.included_curves().iter().filter(|c| !c.construction) {
        if let Some(pts) = spatial.included_curve_samples(inc) {
            push_point_span(inc.id, &pts, open);
        }
    }
    for proj in spatial.projected_curves() {
        push_point_span(proj.id, &proj.projected_points, open);
    }
    for cof in spatial.curves_on_face().iter().filter(|c| !c.construction) {
        let pts: Vec<[f64; 3]> = cof
            .fit_points
            .iter()
            .filter_map(|&pid| spatial.point(pid).map(|p| p.position))
            .collect();
        push_point_span(cof.id, &pts, open);
    }
}

fn push_point_span(id: SketchEntityId, pts: &[[f64; 3]], open: &mut Vec<OpenCurve>) {
    if let (Some(&start), Some(&end)) = (pts.first(), pts.last()) {
        open.push(OpenCurve { id, start, end });
    }
}

fn combine_chains(
    mut standalone: Vec<Vec<SketchDirectedCurve>>,
    open: Vec<Vec<SketchDirectedCurve>>,
) -> Vec<Vec<SketchDirectedCurve>> {
    standalone.extend(open);
    standalone.sort_by_key(|chain| chain.iter().map(|c| c.curve.0).min().unwrap_or(u64::MAX));
    standalone
}

fn build_open_chains(curves: Vec<OpenCurve>) -> Vec<Vec<SketchDirectedCurve>> {
    let mut used = vec![false; curves.len()];
    let mut chains = Vec::new();
    while let Some(start_idx) = pick_chain_start(&curves, &used) {
        chains.push(trace_chain(&curves, &mut used, start_idx));
    }
    chains
}

fn pick_chain_start(curves: &[OpenCurve], used: &[bool]) -> Option<usize> {
    let tip = (0..curves.len()).find(|&i| {
        !used[i]
            && (endpoint_degree(curves, used, curves[i].start) == 1
                || endpoint_degree(curves, used, curves[i].end) == 1)
    });
    tip.or_else(|| (0..curves.len()).find(|&i| !used[i]))
}

fn trace_chain(
    curves: &[OpenCurve],
    used: &mut [bool],
    start_idx: usize,
) -> Vec<SketchDirectedCurve> {
    let first = &curves[start_idx];
    let reverse_first = endpoint_degree(curves, used, first.start) > 1
        && endpoint_degree(curves, used, first.end) == 1;
    used[start_idx] = true;
    let mut chain = vec![directed(first.id, reverse_first)];
    let mut tip = if reverse_first {
        first.start
    } else {
        first.end
    };
    while let Some((next_idx, rev, next_tip)) = next_connected(curves, used, tip) {
        used[next_idx] = true;
        chain.push(directed(curves[next_idx].id, rev));
        tip = next_tip;
    }
    chain
}

fn next_connected(
    curves: &[OpenCurve],
    used: &[bool],
    tip: [f64; 3],
) -> Option<(usize, bool, [f64; 3])> {
    for (idx, curve) in curves.iter().enumerate() {
        if used[idx] {
            continue;
        }
        if coincident(curve.start, tip) {
            return Some((idx, false, curve.end));
        }
        if coincident(curve.end, tip) {
            return Some((idx, true, curve.start));
        }
    }
    None
}

fn endpoint_degree(curves: &[OpenCurve], used: &[bool], pt: [f64; 3]) -> usize {
    curves
        .iter()
        .enumerate()
        .filter(|&(i, _)| !used[i])
        .map(|(_, c)| usize::from(coincident(c.start, pt)) + usize::from(coincident(c.end, pt)))
        .sum()
}

fn coincident(a: [f64; 3], b: [f64; 3]) -> bool {
    let tol = crate::tolerances::PLANARITY_SEW_TOL;
    let dx = a[0] - b[0];
    let dy = a[1] - b[1];
    let dz = a[2] - b[2];
    dx * dx + dy * dy + dz * dz <= tol * tol
}

fn directed(curve: SketchEntityId, reversed: bool) -> SketchDirectedCurve {
    SketchDirectedCurve { curve, reversed }
}

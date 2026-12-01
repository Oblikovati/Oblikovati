// SPDX-License-Identifier: GPL-2.0-only
//! Convert parsed DXF entities into 2D sketch geometry and optional constraints.
use super::dxf::DxfEntity2D;
use oblikovati_model::document_sketch::DocumentSketchId;
use oblikovati_model::history::RecipeReservations;
use oblikovati_model::parameter::ParameterCollection;
use oblikovati_model::sketch::{LineRelation, PlanarConstraint, Sketch2D, SketchEntityId};

const ENDPOINT_MERGE_TOL_CM: f64 = 1e-5;
const ANGLE_TOL: f64 = 1e-4;

/// Options controlling how parsed DXF entities are converted into sketch entities.
#[derive(Clone, Copy, Debug)]
pub(crate) struct AcadImportBuildOptions {
    pub scale_to_cm: f64,
    pub constrain_end_points: bool,
    pub apply_geometric_constraints: bool,
}

struct ImportedLine {
    id: SketchEntityId,
    start: [f64; 2],
    end: [f64; 2],
}

struct ImportedCircle {
    id: SketchEntityId,
    center: [f64; 2],
    radius: f64,
}

/// Append DXF entities (and optional endpoint/geometric constraints) into `geom`.
pub(crate) fn append_dxf_entities(
    geom: &mut Sketch2D,
    sketch_id: DocumentSketchId,
    ids: &mut RecipeReservations<'_>,
    parameters: &ParameterCollection<u64>,
    entities: &[DxfEntity2D],
    options: AcadImportBuildOptions,
) -> Result<usize, String> {
    let scale = options.scale_to_cm;
    let mut shared_points: Vec<(SketchEntityId, [f64; 2])> = Vec::new();
    let mut lines: Vec<ImportedLine> = Vec::new();
    let mut circles: Vec<ImportedCircle> = Vec::new();
    let mut added = 0usize;

    for entity in entities {
        match *entity {
            DxfEntity2D::Line(a, b) => {
                let start = [a[0] * scale, a[1] * scale];
                let end = [b[0] * scale, b[1] * scale];
                let p0 = alloc_or_reuse_point(
                    geom,
                    ids,
                    &mut shared_points,
                    start,
                    options.constrain_end_points,
                )?;
                let p1 = alloc_or_reuse_point(
                    geom,
                    ids,
                    &mut shared_points,
                    end,
                    options.constrain_end_points,
                )?;
                if p0 == p1 {
                    continue;
                }
                let lid = ids.allocate_sketch_entity().map_err(|e| e.to_string())?;
                geom.add_line(lid, [p0, p1]).map_err(|e| e.to_string())?;
                lines.push(ImportedLine {
                    id: lid,
                    start,
                    end,
                });
                added += 1;
            }
            DxfEntity2D::Circle(c, r) => {
                let center = [c[0] * scale, c[1] * scale];
                let radius = r * scale;
                if radius <= 1e-9 {
                    continue;
                }
                let cid = ids.allocate_sketch_entity().map_err(|e| e.to_string())?;
                let eid = ids.allocate_sketch_entity().map_err(|e| e.to_string())?;
                geom.add_point(cid, center).map_err(|e| e.to_string())?;
                geom.add_circle(eid, cid, radius)
                    .map_err(|e| e.to_string())?;
                circles.push(ImportedCircle {
                    id: eid,
                    center,
                    radius,
                });
                added += 1;
            }
            DxfEntity2D::Arc {
                center,
                radius,
                start_deg,
                end_deg,
            } => {
                let c = [center[0] * scale, center[1] * scale];
                let r = radius * scale;
                if r <= 1e-9 {
                    continue;
                }
                let s_rad = start_deg.to_radians();
                let e_rad = end_deg.to_radians();
                let start = [c[0] + r * s_rad.cos(), c[1] + r * s_rad.sin()];
                let end = [c[0] + r * e_rad.cos(), c[1] + r * e_rad.sin()];
                let cid = ids.allocate_sketch_entity().map_err(|e| e.to_string())?;
                geom.add_point(cid, c).map_err(|e| e.to_string())?;
                let p0 = alloc_or_reuse_point(
                    geom,
                    ids,
                    &mut shared_points,
                    start,
                    options.constrain_end_points,
                )?;
                let p1 = alloc_or_reuse_point(
                    geom,
                    ids,
                    &mut shared_points,
                    end,
                    options.constrain_end_points,
                )?;
                let aid = ids.allocate_sketch_entity().map_err(|e| e.to_string())?;
                geom.add_arc(aid, cid, [p0, p1], true)
                    .map_err(|e| e.to_string())?;
                added += 1;
            }
            DxfEntity2D::Point(p) => {
                let pos = [p[0] * scale, p[1] * scale];
                let pid = ids.allocate_sketch_entity().map_err(|e| e.to_string())?;
                geom.add_point(pid, pos).map_err(|e| e.to_string())?;
                added += 1;
            }
        }
    }

    if options.constrain_end_points && options.apply_geometric_constraints {
        apply_geometric_relations(geom, sketch_id, ids, parameters, &lines, &circles)?;
    }

    Ok(added)
}

fn alloc_or_reuse_point(
    geom: &mut Sketch2D,
    ids: &mut RecipeReservations<'_>,
    shared: &mut Vec<(SketchEntityId, [f64; 2])>,
    pos: [f64; 2],
    merge: bool,
) -> Result<SketchEntityId, String> {
    if merge
        && let Some(&(existing, _)) = shared
            .iter()
            .find(|(_, p)| (p[0] - pos[0]).hypot(p[1] - pos[1]) <= ENDPOINT_MERGE_TOL_CM)
    {
        return Ok(existing);
    }
    let pid = ids.allocate_sketch_entity().map_err(|e| e.to_string())?;
    geom.add_point(pid, pos).map_err(|e| e.to_string())?;
    if merge {
        shared.push((pid, pos));
    }
    Ok(pid)
}

fn apply_geometric_relations(
    geom: &mut Sketch2D,
    sketch_id: DocumentSketchId,
    ids: &mut RecipeReservations<'_>,
    parameters: &ParameterCollection<u64>,
    lines: &[ImportedLine],
    circles: &[ImportedCircle],
) -> Result<(), String> {
    let mut candidates: Vec<PlanarConstraint> = Vec::new();
    for i in 0..lines.len() {
        let Some(dir_a) = unit_dir(lines[i].start, lines[i].end) else {
            continue;
        };
        for j in (i + 1)..lines.len() {
            let Some(dir_b) = unit_dir(lines[j].start, lines[j].end) else {
                continue;
            };
            let cross = (dir_a[0] * dir_b[1] - dir_a[1] * dir_b[0]).abs();
            let dot = (dir_a[0] * dir_b[0] + dir_a[1] * dir_b[1]).abs();
            if cross <= ANGLE_TOL {
                candidates.push(PlanarConstraint::Lines {
                    lines: [lines[i].id, lines[j].id],
                    relation: LineRelation::Parallel,
                });
            } else if dot <= ANGLE_TOL {
                candidates.push(PlanarConstraint::Lines {
                    lines: [lines[i].id, lines[j].id],
                    relation: LineRelation::Perpendicular,
                });
            }
        }
    }
    for i in 0..circles.len() {
        for j in (i + 1)..circles.len() {
            let dist = (circles[i].center[0] - circles[j].center[0])
                .hypot(circles[i].center[1] - circles[j].center[1]);
            if dist <= ENDPOINT_MERGE_TOL_CM {
                candidates.push(PlanarConstraint::Concentric {
                    curves: [circles[i].id, circles[j].id],
                });
            }
            if (circles[i].radius - circles[j].radius).abs() <= ENDPOINT_MERGE_TOL_CM {
                candidates.push(PlanarConstraint::EqualRadius {
                    curves: [circles[i].id, circles[j].id],
                });
            }
        }
    }

    let mut current_dof = geom
        .analyze(parameters, 1e-9)
        .map_err(|e| e.to_string())?
        .degrees_of_freedom;

    for relation in candidates {
        let mut trial = geom.clone();
        let probe_id = oblikovati_model::sketch::SketchConstraintId(u64::MAX - 1);
        if trial.add_constraint(probe_id, relation.clone()).is_err() {
            continue;
        }
        let Ok(structure) = trial.analyze(parameters, 1e-9) else {
            continue;
        };
        if structure.degrees_of_freedom < current_dof {
            let cid = ids
                .allocate_sketch_constraint(sketch_id)
                .map_err(|e| e.to_string())?;
            geom.add_constraint(cid, relation)
                .map_err(|e| e.to_string())?;
            current_dof = structure.degrees_of_freedom;
        }
    }

    Ok(())
}

fn unit_dir(a: [f64; 2], b: [f64; 2]) -> Option<[f64; 2]> {
    let dx = b[0] - a[0];
    let dy = b[1] - a[1];
    let len = dx.hypot(dy);
    if len <= 1e-9 {
        return None;
    }
    Some([dx / len, dy / len])
}

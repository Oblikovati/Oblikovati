// SPDX-License-Identifier: GPL-2.0-only
//! Corner bend entity builder for `sketch3d.addEntity` (`kind = "bend"`).

use super::super::*;
use crate::{
    spatial_sketch::{
        SpatialSketchArc, SpatialSketchPoint, SpatialSketchRadiusAnnotation, SpatialSketchRecipe,
        compute_corner_bend,
    },
    tolerances::{DIRECTION_TOL, GEOMETRIC_COINCIDENCE_TOL},
};

pub(in crate::slices::sketch3d_wire) fn add_bend(
    params: &ParameterSheet,
    recipe: &mut SpatialSketchRecipe,
    ids: &mut RecipeIdAllocator,
    request: &AddSketch3DEntityArgs,
) -> Result<AddSketch3DEntityResult, Error> {
    let [id1, id2] = require_two_bend_lines(request)?;
    let radius = eval_length_cm(params, "radius", &request.radius)?;
    let (l1, l2) = (find_line_idx(recipe, id1)?, find_line_idx(recipe, id2)?);
    let c = find_shared_corner(recipe, (id1, id2), (l1, l2))?;
    let bend = compute_corner_bend(c.corner, c.other_a, c.other_b, radius).map_err(Error)?;
    commit_bend_arc(recipe, ids, [l1, l2], &c, &bend, radius, request)
}

fn require_two_bend_lines(request: &AddSketch3DEntityArgs) -> Result<[u64; 2], Error> {
    let lines = request.lines.as_deref().unwrap_or(&[]);
    if lines.len() != 2 {
        return Err(Error(format!(
            "sketch3d.addEntity: bend needs 2 line ids, got {}",
            lines.len()
        )));
    }
    Ok([lines[0], lines[1]])
}

fn commit_bend_arc(
    recipe: &mut SpatialSketchRecipe,
    ids: &mut RecipeIdAllocator,
    lines: [usize; 2],
    corner: &SharedCorner,
    bend: &crate::spatial_sketch::ComputedBend,
    radius: f64,
    request: &AddSketch3DEntityArgs,
) -> Result<AddSketch3DEntityResult, Error> {
    let [cid, sid, eid] = push_bend_points(recipe, ids, bend)?;
    let aid = alloc_entity_id(ids)?;
    recipe.lines[lines[0]].endpoints[corner.l1_slot] = sid;
    recipe.lines[lines[1]].endpoints[corner.l2_slot] = eid;
    let arc = build_bend_arc(aid, [cid, sid, eid], bend, radius, request.construction);
    recipe.arcs.push(arc);
    push_bend_radius_annotation(recipe, ids, aid, bend, radius)?;
    let pts = Some(vec![cid.0, sid.0, eid.0]);
    Ok(entities::entity_reply(aid.0, &request.kind, pts))
}

fn push_bend_radius_annotation(
    recipe: &mut SpatialSketchRecipe,
    ids: &mut RecipeIdAllocator,
    arc: SketchEntityId,
    bend: &crate::spatial_sketch::ComputedBend,
    radius_cm: f64,
) -> Result<(), Error> {
    let radius_mm = radius_cm * 10.0;
    let ann = SpatialSketchRadiusAnnotation {
        id: alloc_entity_id(ids)?,
        arc,
        radius_mm,
        equal_linked: has_equal_bend_radius(recipe, radius_mm),
        text_position: bend_annotation_position(bend),
    };
    recipe.radius_annotations.push(ann);
    Ok(())
}

fn has_equal_bend_radius(recipe: &SpatialSketchRecipe, radius_mm: f64) -> bool {
    recipe
        .radius_annotations
        .iter()
        .any(|a| (a.radius_mm - radius_mm).abs() < DIRECTION_TOL)
}

fn bend_annotation_position(bend: &crate::spatial_sketch::ComputedBend) -> [f64; 3] {
    std::array::from_fn(|i| {
        let mid = 0.5 * (bend.tangent_a[i] + bend.tangent_b[i]);
        bend.center[i] + 0.35 * (mid - bend.center[i])
    })
}

fn push_bend_points(
    recipe: &mut SpatialSketchRecipe,
    ids: &mut RecipeIdAllocator,
    bend: &crate::spatial_sketch::ComputedBend,
) -> Result<[SketchEntityId; 3], Error> {
    let mut out = [SketchEntityId(0); 3];
    for (slot, position) in out
        .iter_mut()
        .zip([bend.center, bend.tangent_a, bend.tangent_b])
    {
        *slot = alloc_entity_id(ids)?;
        recipe.points.push(SpatialSketchPoint {
            id: *slot,
            position,
        });
    }
    Ok(out)
}

fn build_bend_arc(
    id: SketchEntityId,
    pts: [SketchEntityId; 3],
    bend: &crate::spatial_sketch::ComputedBend,
    radius: f64,
    construction: bool,
) -> SpatialSketchArc {
    SpatialSketchArc {
        id,
        center: pts[0],
        start: pts[1],
        end: pts[2],
        normal: bend.normal,
        radius,
        sweep_radians: bend.sweep_radians,
        construction,
    }
}

fn find_line_idx(recipe: &SpatialSketchRecipe, id: u64) -> Result<usize, Error> {
    recipe
        .lines
        .iter()
        .position(|l| l.id.0 == id)
        .ok_or_else(|| Error(format!("sketch3d.addEntity: no line with id {id}")))
}

struct SharedCorner {
    corner: [f64; 3],
    other_a: [f64; 3],
    other_b: [f64; 3],
    l1_slot: usize,
    l2_slot: usize,
}

fn recipe_point_pos(recipe: &SpatialSketchRecipe, id: SketchEntityId) -> Result<[f64; 3], Error> {
    recipe
        .points
        .iter()
        .find(|p| p.id == id)
        .map(|p| p.position)
        .ok_or_else(|| Error(format!("sketch3d.addEntity: missing point {}", id.0)))
}

fn find_shared_corner(
    recipe: &SpatialSketchRecipe,
    (l1_id, l2_id): (u64, u64),
    (l1_idx, l2_idx): (usize, usize),
) -> Result<SharedCorner, Error> {
    let (l1_ep, p1) = line_endpoints_and_coords(recipe, l1_idx)?;
    let (l2_ep, p2) = line_endpoints_and_coords(recipe, l2_idx)?;
    for (i, &corner) in p1.iter().enumerate() {
        if let Some(j) = matching_corner_slot(l1_ep[i], corner, l2_ep, p2) {
            return Ok(shared_corner(corner, (p1[1 - i], p2[1 - j]), (i, j)));
        }
    }
    Err(Error(format!(
        "sketch3d.addEntity: bend lines [{l1_id}, {l2_id}] do not share an endpoint (expected two connected lines)"
    )))
}

fn shared_corner(
    corner: [f64; 3],
    (other_a, other_b): ([f64; 3], [f64; 3]),
    (l1_slot, l2_slot): (usize, usize),
) -> SharedCorner {
    SharedCorner {
        corner,
        other_a,
        other_b,
        l1_slot,
        l2_slot,
    }
}

fn line_endpoints_and_coords(
    recipe: &SpatialSketchRecipe,
    line_idx: usize,
) -> Result<([SketchEntityId; 2], [[f64; 3]; 2]), Error> {
    let ep = recipe.lines[line_idx].endpoints;
    let pts = [
        recipe_point_pos(recipe, ep[0])?,
        recipe_point_pos(recipe, ep[1])?,
    ];
    Ok((ep, pts))
}

fn matching_corner_slot(
    id_a: SketchEntityId,
    pos_a: [f64; 3],
    l2_ep: [SketchEntityId; 2],
    p2: [[f64; 3]; 2],
) -> Option<usize> {
    let tol2 = GEOMETRIC_COINCIDENCE_TOL * GEOMETRIC_COINCIDENCE_TOL;
    p2.iter().enumerate().find_map(|(j, &b)| {
        let d2 = (pos_a[0] - b[0]).powi(2) + (pos_a[1] - b[1]).powi(2) + (pos_a[2] - b[2]).powi(2);
        (id_a == l2_ep[j] || d2 < tol2).then_some(j)
    })
}

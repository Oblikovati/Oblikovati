// SPDX-License-Identifier: GPL-2.0-only
//! Entity enumeration (`sketch3d.entities`) and creation (`sketch3d.addEntity`).

use super::*;
use crate::spatial_sketch::{
    SpatialEquationCoordinateSystem, SpatialSketchArc, SpatialSketchLine, SpatialSketchPoint,
    SpatialSketchRecipe,
};
use oblikovati_api::types::*;

pub(super) fn list(
    sketches: &DocumentSketches,
    doc_guid: &str,
    request: Sketch3DArgs,
) -> Result<Vec<u8>, Error> {
    let sketch = spatial_at(sketches, request.sketch_index)?;
    let mut emitter = EntityEmitter {
        sketch,
        doc_guid,
        out: Vec::with_capacity(entity_count(sketch)),
    };
    append_primitives(&mut emitter)?;
    append_curves(&mut emitter)?;
    append_derived(&mut emitter)?;
    encode_reply(&EnumerateEntities3DResult {
        entities: Some(emitter.out),
    })
}

struct EntityEmitter<'a> {
    sketch: &'a SpatialSketch,
    doc_guid: &'a str,
    out: Vec<Sketch3DEntityInfo>,
}

impl EntityEmitter<'_> {
    fn push(
        &mut self,
        id: SketchEntityId,
        kind: Sketch3DEntityKind,
        construction: bool,
        points: Vec<[f64; 3]>,
        radius: f64,
        coordinate_system: String,
    ) -> Result<(), Error> {
        let index = wire_count(self.out.len())?;
        let pts =
            (!points.is_empty()).then(|| points.into_iter().map(|p| Some(p.to_vec())).collect());
        let moveable_status = if self.sketch.is_entity_fixed(id) {
            "fixed"
        } else {
            "free"
        };
        self.out.push(Sketch3DEntityInfo {
            index,
            id: id.0,
            kind: kind.0.into_owned(),
            construction,
            points: pts,
            radius,
            reference_key: format!("{}:sketch3d:{}:{}", self.doc_guid, self.sketch.id().0, id.0),
            moveable_status: moveable_status.to_owned(),
            coordinate_system,
        });
        Ok(())
    }
}

fn append_primitives(emit: &mut EntityEmitter<'_>) -> Result<(), Error> {
    for pt in emit.sketch.points() {
        emit.push(
            pt.id,
            SKETCH3_D_ENTITY_POINT,
            false,
            vec![pt.position],
            0.0,
            String::new(),
        )?;
    }
    for line in emit.sketch.lines() {
        let pts = emit
            .sketch
            .line_endpoints(line)
            .map(|(a, b)| vec![a, b])
            .unwrap_or_default();
        emit.push(
            line.id,
            SKETCH3_D_ENTITY_LINE,
            line.construction,
            pts,
            0.0,
            String::new(),
        )?;
    }
    for arc in emit.sketch.arcs() {
        let pts = emit
            .sketch
            .arc_points(arc)
            .map(|(c, s, e)| vec![c, s, e])
            .unwrap_or_default();
        emit.push(
            arc.id,
            SKETCH3_D_ENTITY_ARC,
            arc.construction,
            pts,
            arc.radius,
            String::new(),
        )?;
    }
    Ok(())
}

fn append_curves(emit: &mut EntityEmitter<'_>) -> Result<(), Error> {
    for sp in emit.sketch.splines() {
        let kind = if sp.is_interpolation() {
            SKETCH3_D_ENTITY_SPLINE
        } else {
            SKETCH3_D_ENTITY_CONTROL_POINT_SPLINE
        };
        let pts = sp
            .control_vertices
            .iter()
            .filter_map(|id| emit.sketch.point(*id).map(|p| p.position))
            .collect();
        emit.push(sp.id, kind, sp.construction, pts, 0.0, String::new())?;
    }
    for h in emit.sketch.helices() {
        let pts = vec![h.axis_start, h.axis_end, h.start_point];
        emit.push(
            h.id,
            SKETCH3_D_ENTITY_HELICAL,
            h.construction,
            pts,
            h.diameter * 0.5,
            String::new(),
        )?;
    }
    for eq in emit.sketch.equation_curves() {
        let cs = eq_coord_system_name(eq.coordinate_system);
        let pts = [eq.start_point, eq.end_point]
            .iter()
            .filter_map(|id| emit.sketch.point(*id).map(|p| p.position))
            .collect();
        emit.push(
            eq.id,
            SKETCH3_D_ENTITY_EQUATION_CURVE,
            eq.construction,
            pts,
            0.0,
            cs,
        )?;
    }
    Ok(())
}

fn eq_coord_system_name(cs: SpatialEquationCoordinateSystem) -> String {
    match cs {
        SpatialEquationCoordinateSystem::Cartesian => String::new(),
        SpatialEquationCoordinateSystem::Cylindrical => "cylindrical".to_owned(),
        SpatialEquationCoordinateSystem::Spherical => "spherical".to_owned(),
    }
}

fn append_derived(emit: &mut EntityEmitter<'_>) -> Result<(), Error> {
    for c in emit.sketch.curves_on_face() {
        let pts = c
            .fit_points
            .iter()
            .filter_map(|id| emit.sketch.point(*id).map(|p| p.position))
            .collect();
        emit.push(
            c.id,
            SKETCH3_D_ENTITY_ON_FACE,
            c.construction,
            pts,
            0.0,
            String::new(),
        )?;
    }
    for c in emit.sketch.included_curves() {
        emit.push(
            c.id,
            SKETCH3_D_ENTITY_INCLUDED_CURVE,
            false,
            Vec::new(),
            0.0,
            String::new(),
        )?;
    }
    for c in emit.sketch.intersection_curves() {
        let pts = c
            .endpoints
            .iter()
            .filter_map(|id| emit.sketch.point(*id).map(|p| p.position))
            .collect();
        emit.push(
            c.id,
            SKETCH3_D_ENTITY_INTERSECTION,
            c.construction,
            pts,
            0.0,
            String::new(),
        )?;
    }
    for c in emit.sketch.projected_curves() {
        emit.push(
            c.id,
            SKETCH3_D_ENTITY_PROJECT_TO_SURFACE,
            false,
            c.projected_points.clone(),
            0.0,
            String::new(),
        )?;
    }
    for c in emit.sketch.silhouette_curves() {
        let pts = c.segments.iter().flat_map(|seg| [seg[0], seg[1]]).collect();
        emit.push(
            c.id,
            SKETCH3_D_ENTITY_SILHOUETTE,
            c.construction,
            pts,
            0.0,
            String::new(),
        )?;
    }
    Ok(())
}

pub(super) fn add(
    sketches: &mut DocumentSketches,
    params: &ParameterSheet,
    ids: &mut RecipeIdAllocator,
    request: AddSketch3DEntityArgs,
) -> Result<Vec<u8>, Error> {
    let mut recipe = spatial_at(sketches, request.sketch_index)?.recipe();
    let result = add_entity_to_recipe(params, &mut recipe, ids, &request)?;
    let updated = SpatialSketch::from_recipe(&recipe).map_err(Error)?;
    sketches.replace_spatial(updated).map_err(api_err)?;
    encode_reply(&result)
}

fn add_entity_to_recipe(
    params: &ParameterSheet,
    recipe: &mut SpatialSketchRecipe,
    ids: &mut RecipeIdAllocator,
    request: &AddSketch3DEntityArgs,
) -> Result<AddSketch3DEntityResult, Error> {
    let kind = request.kind.as_str();
    if kind == SKETCH3_D_ENTITY_POINT.0.as_ref() {
        add_point(recipe, ids, request)
    } else if kind == SKETCH3_D_ENTITY_LINE.0.as_ref() {
        add_line(recipe, ids, request)
    } else if kind == SKETCH3_D_ENTITY_ARC.0.as_ref() {
        add_arc(recipe, ids, request)
    } else if kind == SKETCH3_D_ENTITY_BEND.0.as_ref() {
        entities_curves::add_bend(params, recipe, ids, request)
    } else if kind == SKETCH3_D_ENTITY_SPLINE.0.as_ref()
        || kind == SKETCH3_D_ENTITY_CONTROL_POINT_SPLINE.0.as_ref()
    {
        entities_curves::add_spline(recipe, ids, request)
    } else if kind == SKETCH3_D_ENTITY_HELICAL.0.as_ref() || kind == "helix" {
        entities_curves::add_helix(params, recipe, ids, request)
    } else if kind == SKETCH3_D_ENTITY_EQUATION_CURVE.0.as_ref() {
        entities_curves::add_equation_curve(recipe, ids, request)
    } else {
        Err(Error(format!(
            "sketch3d.addEntity: unsupported kind {kind:?}"
        )))
    }
}

fn add_point(
    recipe: &mut SpatialSketchRecipe,
    ids: &mut RecipeIdAllocator,
    request: &AddSketch3DEntityArgs,
) -> Result<AddSketch3DEntityResult, Error> {
    let position = point3_at(&request.points, 0)?;
    let id = alloc_entity_id(ids)?;
    recipe.points.push(SpatialSketchPoint { id, position });
    Ok(AddSketch3DEntityResult {
        entity_id: id.0,
        kind: request.kind.clone(),
        point_i_ds: Some(vec![id.0]),
    })
}

// tol:geometric — 3D sketch endpoint snap window (cm) when reusing an existing sketch point.
const SKETCH3D_POINT_SNAP_TOL2_CM: f64 = 1.0e-12;

fn find_or_alloc_point(
    recipe: &mut SpatialSketchRecipe,
    ids: &mut RecipeIdAllocator,
    position: [f64; 3],
) -> Result<SketchEntityId, Error> {
    if let Some(existing) = recipe.points.iter().find(|p| {
        let dx = p.position[0] - position[0];
        let dy = p.position[1] - position[1];
        let dz = p.position[2] - position[2];
        dx * dx + dy * dy + dz * dz <= SKETCH3D_POINT_SNAP_TOL2_CM
    }) {
        return Ok(existing.id);
    }
    let id = alloc_entity_id(ids)?;
    recipe.points.push(SpatialSketchPoint { id, position });
    Ok(id)
}

fn add_line(
    recipe: &mut SpatialSketchRecipe,
    ids: &mut RecipeIdAllocator,
    request: &AddSketch3DEntityArgs,
) -> Result<AddSketch3DEntityResult, Error> {
    let count = request
        .points
        .as_deref()
        .map_or(0, <[Option<Vec<f64>>]>::len);
    if count != 2 {
        return Err(Error(format!(
            "sketch3d.addEntity: line needs 2 points, got {count}"
        )));
    }
    let (pa, pb) = (
        point3_at(&request.points, 0)?,
        point3_at(&request.points, 1)?,
    );
    let pt_a = find_or_alloc_point(recipe, ids, pa)?;
    let pt_b = find_or_alloc_point(recipe, ids, pb)?;
    let line_id = alloc_entity_id(ids)?;
    recipe.lines.push(SpatialSketchLine {
        id: line_id,
        endpoints: [pt_a, pt_b],
        construction: request.construction,
    });
    Ok(AddSketch3DEntityResult {
        entity_id: line_id.0,
        kind: request.kind.clone(),
        point_i_ds: Some(vec![pt_a.0, pt_b.0]),
    })
}

fn add_arc(
    recipe: &mut SpatialSketchRecipe,
    ids: &mut RecipeIdAllocator,
    request: &AddSketch3DEntityArgs,
) -> Result<AddSketch3DEntityResult, Error> {
    let count = request
        .points
        .as_deref()
        .map_or(0, <[Option<Vec<f64>>]>::len);
    if count != 3 {
        return Err(Error(format!(
            "sketch3d.addEntity: arc needs 3 points, got {count}"
        )));
    }
    let (c, s, e) = (
        point3_at(&request.points, 0)?,
        point3_at(&request.points, 1)?,
        point3_at(&request.points, 2)?,
    );
    let normal = vec3_opt(&request.axis, "axis", [0.0, 0.0, 1.0])?;
    let (cid, sid, eid, aid) = (
        alloc_entity_id(ids)?,
        alloc_entity_id(ids)?,
        alloc_entity_id(ids)?,
        alloc_entity_id(ids)?,
    );
    let (mut arc, end_pos) =
        SpatialSketchArc::from_center_start_end(aid, cid, sid, eid, c, s, e, normal)
            .map_err(Error)?;
    arc.construction = request.construction;
    recipe.points.extend([
        SpatialSketchPoint {
            id: cid,
            position: c,
        },
        SpatialSketchPoint {
            id: sid,
            position: s,
        },
        SpatialSketchPoint {
            id: eid,
            position: end_pos,
        },
    ]);
    recipe.arcs.push(arc);
    Ok(AddSketch3DEntityResult {
        entity_id: aid.0,
        kind: request.kind.clone(),
        point_i_ds: Some(vec![cid.0, sid.0, eid.0]),
    })
}

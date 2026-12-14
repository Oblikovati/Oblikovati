// SPDX-License-Identifier: GPL-2.0-only
//! Entity enumeration (`sketch3d.entities`) and creation (`sketch3d.addEntity`).

use super::*;
use oblikovati_api::types::*;
use oblikovati_model::{
    history::RecipeReservations,
    sketch::SketchEntityId,
    spatial_sketch::{
        SpatialEquationCoordinateSystem, SpatialSketch, SpatialSketchArc, SpatialSketchLine,
        SpatialSketchPoint, SpatialSketchRecipe,
    },
};

pub(super) fn list<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &FileWorkspace<O, W, F>,
    request: Sketch3DArgs,
) -> Result<Vec<u8>, Error> {
    let (document, sketch) = active_spatial_sketch_with_doc(files, request.sketch_index)?;
    let guid = files
        .workspace()
        .identity(document)
        .map_err(api_error)?
        .internal_name;
    let entities = enumerate_entities(sketch, &guid.to_string())?;
    encode(&EnumerateEntities3DResult {
        entities: Some(entities),
    })
}

fn enumerate_entities(
    sketch: &SpatialSketch,
    guid: &str,
) -> Result<Vec<Sketch3DEntityInfo>, Error> {
    let mut out = Vec::with_capacity(entity_count(sketch));
    let mut push = |id: SketchEntityId,
                    kind: Sketch3DEntityKind,
                    construction: bool,
                    points: Vec<[f64; 3]>,
                    radius: f64,
                    coordinate_system: String|
     -> Result<(), Error> {
        let index = wire_count(out.len())?;
        let pts = if points.is_empty() {
            None
        } else {
            Some(points.into_iter().map(|p| Some(p.to_vec())).collect())
        };
        let moveable_status = if sketch.is_entity_fixed(id) {
            "fixed"
        } else {
            "free"
        };
        out.push(Sketch3DEntityInfo {
            index,
            id: id.0,
            kind: kind.0.into_owned(),
            construction,
            points: pts,
            radius,
            reference_key: format!("{guid}:sketch3d:{}:{}", sketch.id().0, id.0),
            moveable_status: moveable_status.to_owned(),
            coordinate_system,
        });
        Ok(())
    };

    for pt in sketch.points() {
        push(
            pt.id,
            SKETCH3_D_ENTITY_POINT,
            false,
            vec![pt.position],
            0.0,
            String::new(),
        )?;
    }
    for line in sketch.lines() {
        let pts = sketch
            .line_endpoints(line)
            .map(|(a, b)| vec![a, b])
            .unwrap_or_default();
        push(
            line.id,
            SKETCH3_D_ENTITY_LINE,
            line.construction,
            pts,
            0.0,
            String::new(),
        )?;
    }
    for arc in sketch.arcs() {
        let pts = sketch
            .arc_points(arc)
            .map(|(c, s, e)| vec![c, s, e])
            .unwrap_or_default();
        push(
            arc.id,
            SKETCH3_D_ENTITY_ARC,
            arc.construction,
            pts,
            arc.radius,
            String::new(),
        )?;
    }
    for spline in sketch.splines() {
        let kind = if spline.is_interpolation() {
            SKETCH3_D_ENTITY_SPLINE
        } else {
            SKETCH3_D_ENTITY_CONTROL_POINT_SPLINE
        };
        let pts: Vec<[f64; 3]> = spline
            .control_vertices
            .iter()
            .filter_map(|id| sketch.point(*id).map(|p| p.position))
            .collect();
        push(
            spline.id,
            kind,
            spline.construction,
            pts,
            0.0,
            String::new(),
        )?;
    }
    for helix in sketch.helices() {
        push(
            helix.id,
            SKETCH3_D_ENTITY_HELICAL,
            helix.construction,
            vec![helix.axis_start, helix.axis_end, helix.start_point],
            helix.diameter * 0.5,
            String::new(),
        )?;
    }
    for eq in sketch.equation_curves() {
        let cs = match eq.coordinate_system {
            SpatialEquationCoordinateSystem::Cartesian => String::new(),
            SpatialEquationCoordinateSystem::Cylindrical => "cylindrical".to_owned(),
            SpatialEquationCoordinateSystem::Spherical => "spherical".to_owned(),
        };
        let mut pts = Vec::new();
        if let Some(s) = sketch.point(eq.start_point) {
            pts.push(s.position);
        }
        if let Some(e) = sketch.point(eq.end_point) {
            pts.push(e.position);
        }
        push(
            eq.id,
            SKETCH3_D_ENTITY_EQUATION_CURVE,
            eq.construction,
            pts,
            0.0,
            cs,
        )?;
    }
    for curve in sketch.curves_on_face() {
        let pts: Vec<[f64; 3]> = curve
            .fit_points
            .iter()
            .filter_map(|pid| sketch.point(*pid).map(|p| p.position))
            .collect();
        push(
            curve.id,
            SKETCH3_D_ENTITY_ON_FACE,
            curve.construction,
            pts,
            0.0,
            String::new(),
        )?;
    }
    for curve in sketch.included_curves() {
        push(
            curve.id,
            SKETCH3_D_ENTITY_INCLUDED_CURVE,
            false,
            Vec::new(),
            0.0,
            String::new(),
        )?;
    }
    for curve in sketch.intersection_curves() {
        let pts: Vec<[f64; 3]> = curve
            .endpoints
            .iter()
            .filter_map(|pid| sketch.point(*pid).map(|p| p.position))
            .collect();
        push(
            curve.id,
            SKETCH3_D_ENTITY_INTERSECTION,
            curve.construction,
            pts,
            0.0,
            String::new(),
        )?;
    }
    for curve in sketch.projected_curves() {
        push(
            curve.id,
            SKETCH3_D_ENTITY_PROJECT_TO_SURFACE,
            false,
            curve.projected_points.clone(),
            0.0,
            String::new(),
        )?;
    }
    for curve in sketch.silhouette_curves() {
        let mut pts = Vec::with_capacity(curve.segments.len() * 2);
        for seg in &curve.segments {
            pts.push(seg[0]);
            pts.push(seg[1]);
        }
        push(
            curve.id,
            SKETCH3_D_ENTITY_SILHOUETTE,
            curve.construction,
            pts,
            0.0,
            String::new(),
        )?;
    }
    Ok(out)
}

pub(super) fn add<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    request: AddSketch3DEntityArgs,
) -> Result<Vec<u8>, Error> {
    let document = active_host(files)?;
    let mut commands = files.commands(document).map_err(api_error)?;
    commands
        .run_projected(
            "Add 3D Sketch Geometry",
            |snapshot, ids| {
                let sketch = spatial_at(snapshot, request.sketch_index)?;
                let mut recipe = sketch.recipe();
                let result = add_entity_to_recipe(snapshot, &mut recipe, ids, &request)?;
                let updated = SpatialSketch::from_recipe(&recipe).map_err(Error)?;
                snapshot
                    .sketches
                    .replace_spatial(updated)
                    .map_err(api_error)?;
                Ok(result)
            },
            |_snapshot, result| encode(&result),
        )
        .map_err(api_error)
}

fn add_entity_to_recipe(
    snapshot: &DocumentSnapshot,
    recipe: &mut SpatialSketchRecipe,
    ids: &mut RecipeReservations<'_>,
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
        entities_curves::add_bend(snapshot, recipe, ids, request)
    } else if kind == SKETCH3_D_ENTITY_SPLINE.0.as_ref()
        || kind == SKETCH3_D_ENTITY_CONTROL_POINT_SPLINE.0.as_ref()
    {
        entities_curves::add_spline(recipe, ids, request)
    } else if kind == SKETCH3_D_ENTITY_HELICAL.0.as_ref() || kind == "helix" {
        entities_curves::add_helix(snapshot, recipe, ids, request)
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
    ids: &mut RecipeReservations<'_>,
    request: &AddSketch3DEntityArgs,
) -> Result<AddSketch3DEntityResult, Error> {
    let position = point3_at(&request.points, 0)?;
    let id = ids.allocate_sketch_entity().map_err(api_error)?;
    recipe.points.push(SpatialSketchPoint { id, position });
    Ok(AddSketch3DEntityResult {
        entity_id: id.0,
        kind: request.kind.clone(),
        point_i_ds: Some(vec![id.0]),
    })
}

fn add_line(
    recipe: &mut SpatialSketchRecipe,
    ids: &mut RecipeReservations<'_>,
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
    let pos_a = point3_at(&request.points, 0)?;
    let pos_b = point3_at(&request.points, 1)?;
    let pt_a = ids.allocate_sketch_entity().map_err(api_error)?;
    let pt_b = ids.allocate_sketch_entity().map_err(api_error)?;
    let line_id = ids.allocate_sketch_entity().map_err(api_error)?;
    recipe.points.push(SpatialSketchPoint {
        id: pt_a,
        position: pos_a,
    });
    recipe.points.push(SpatialSketchPoint {
        id: pt_b,
        position: pos_b,
    });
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
    ids: &mut RecipeReservations<'_>,
    request: &AddSketch3DEntityArgs,
) -> Result<AddSketch3DEntityResult, Error> {
    let count = request
        .points
        .as_deref()
        .map_or(0, <[Option<Vec<f64>>]>::len);
    if count != 3 {
        return Err(Error(format!(
            "sketch3d.addEntity: arc needs 3 points (center,start,end), got {count}"
        )));
    }
    let center_pos = point3_at(&request.points, 0)?;
    let start_pos = point3_at(&request.points, 1)?;
    let end_hint = point3_at(&request.points, 2)?;
    let normal_hint = vec3_opt(&request.axis, "axis", [0.0, 0.0, 1.0])?;
    let center_id = ids.allocate_sketch_entity().map_err(api_error)?;
    let start_id = ids.allocate_sketch_entity().map_err(api_error)?;
    let end_id = ids.allocate_sketch_entity().map_err(api_error)?;
    let arc_id = ids.allocate_sketch_entity().map_err(api_error)?;
    let (mut arc, end_pos) = SpatialSketchArc::from_center_start_end(
        arc_id,
        center_id,
        start_id,
        end_id,
        center_pos,
        start_pos,
        end_hint,
        normal_hint,
    )
    .map_err(Error)?;
    arc.construction = request.construction;
    recipe.points.push(SpatialSketchPoint {
        id: center_id,
        position: center_pos,
    });
    recipe.points.push(SpatialSketchPoint {
        id: start_id,
        position: start_pos,
    });
    recipe.points.push(SpatialSketchPoint {
        id: end_id,
        position: end_pos,
    });
    recipe.arcs.push(arc);
    Ok(AddSketch3DEntityResult {
        entity_id: arc_id.0,
        kind: request.kind.clone(),
        point_i_ds: Some(vec![center_id.0, start_id.0, end_id.0]),
    })
}

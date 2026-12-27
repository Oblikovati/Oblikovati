// SPDX-License-Identifier: GPL-2.0-only
//! Entity enumeration (`sketch3d.entities`) and creation (`sketch3d.addEntity`).

use super::*;
use crate::spatial_sketch::{
    SpatialEquationCoordinateSystem, SpatialSketchArc, SpatialSketchCircle, SpatialSketchLine,
    SpatialSketchPoint, SpatialSketchRecipe,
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
        let moveable = if self.sketch.is_entity_fixed(id) {
            "fixed"
        } else {
            "free"
        };
        let key = format!("{}:sketch3d:{}:{}", self.doc_guid, self.sketch.id().0, id.0);
        let info = Sketch3DEntityInfo {
            index,
            id: id.0,
            kind: kind.0.into_owned(),
            construction,
            points: pts,
            radius,
            reference_key: key,
            moveable_status: moveable.to_owned(),
            coordinate_system,
        };
        self.out.push(info);
        Ok(())
    }
}

fn append_primitives(emit: &mut EntityEmitter<'_>) -> Result<(), Error> {
    append_points(emit)?;
    append_lines(emit)?;
    append_arcs(emit)?;
    append_circles(emit)
}

fn append_points(emit: &mut EntityEmitter<'_>) -> Result<(), Error> {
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
    Ok(())
}

fn append_lines(emit: &mut EntityEmitter<'_>) -> Result<(), Error> {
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
    Ok(())
}

fn append_arcs(emit: &mut EntityEmitter<'_>) -> Result<(), Error> {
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

fn append_circles(emit: &mut EntityEmitter<'_>) -> Result<(), Error> {
    for circle in emit.sketch.circles() {
        let frame = vec![circle.center, circle.normal, circle.x_axis];
        emit.push(
            circle.id,
            SKETCH3_D_ENTITY_CIRCLE,
            circle.construction,
            frame,
            circle.radius,
            String::new(),
        )?;
    }
    Ok(())
}

fn append_curves(emit: &mut EntityEmitter<'_>) -> Result<(), Error> {
    append_splines(emit)?;
    append_helices(emit)?;
    append_equation_curves(emit)
}

fn append_splines(emit: &mut EntityEmitter<'_>) -> Result<(), Error> {
    for sp in emit.sketch.splines() {
        let kind = if sp.is_interpolation() {
            SKETCH3_D_ENTITY_SPLINE
        } else {
            SKETCH3_D_ENTITY_CONTROL_POINT_SPLINE
        };
        let pts = collect_point_positions(emit.sketch, &sp.control_vertices);
        emit.push(sp.id, kind, sp.construction, pts, 0.0, String::new())?;
    }
    Ok(())
}

fn append_helices(emit: &mut EntityEmitter<'_>) -> Result<(), Error> {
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
    Ok(())
}

fn append_equation_curves(emit: &mut EntityEmitter<'_>) -> Result<(), Error> {
    for eq in emit.sketch.equation_curves() {
        let cs = eq_coord_system_name(eq.coordinate_system);
        let pts = collect_point_positions(emit.sketch, &[eq.start_point, eq.end_point]);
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
    append_surface_derived(emit)?;
    append_projected_derived(emit)
}

fn append_surface_derived(emit: &mut EntityEmitter<'_>) -> Result<(), Error> {
    append_curves_on_face(emit)?;
    append_included_curves(emit)?;
    append_intersections_derived(emit)
}

fn append_curves_on_face(emit: &mut EntityEmitter<'_>) -> Result<(), Error> {
    for c in emit.sketch.curves_on_face() {
        let pts = collect_point_positions(emit.sketch, &c.fit_points);
        emit.push(
            c.id,
            SKETCH3_D_ENTITY_ON_FACE,
            c.construction,
            pts,
            0.0,
            String::new(),
        )?;
    }
    Ok(())
}

fn append_included_curves(emit: &mut EntityEmitter<'_>) -> Result<(), Error> {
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
    Ok(())
}

fn append_intersections_derived(emit: &mut EntityEmitter<'_>) -> Result<(), Error> {
    for c in emit.sketch.intersection_curves() {
        let pts = emit.sketch.intersection_path(c).unwrap_or_default();
        emit.push(
            c.id,
            SKETCH3_D_ENTITY_INTERSECTION,
            c.construction,
            pts,
            0.0,
            String::new(),
        )?;
    }
    Ok(())
}

fn append_projected_derived(emit: &mut EntityEmitter<'_>) -> Result<(), Error> {
    for c in emit.sketch.projected_curves() {
        let pts = c.projected_points.clone();
        emit.push(
            c.id,
            SKETCH3_D_ENTITY_PROJECT_TO_SURFACE,
            false,
            pts,
            0.0,
            String::new(),
        )?;
    }
    append_silhouettes_derived(emit)
}

fn append_silhouettes_derived(emit: &mut EntityEmitter<'_>) -> Result<(), Error> {
    for c in emit.sketch.silhouette_curves() {
        emit.push(
            c.id,
            SKETCH3_D_ENTITY_SILHOUETTE,
            c.construction,
            c.step_points(),
            c.radius(),
            String::new(),
        )?;
    }
    Ok(())
}

fn collect_point_positions(sketch: &SpatialSketch, ids: &[SketchEntityId]) -> Vec<[f64; 3]> {
    ids.iter()
        .filter_map(|id| sketch.point(*id).map(|p| p.position))
        .collect()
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
    match request.kind.as_str() {
        k if k == SKETCH3_D_ENTITY_POINT.0.as_ref() => add_point(recipe, ids, request),
        k if k == SKETCH3_D_ENTITY_LINE.0.as_ref() => add_line(recipe, ids, request),
        k if k == SKETCH3_D_ENTITY_ARC.0.as_ref() => add_arc(recipe, ids, request),
        k if k == SKETCH3_D_ENTITY_CIRCLE.0.as_ref() => add_circle(params, recipe, ids, request),
        _ => add_curve_entity_to_recipe(params, recipe, ids, request),
    }
}

fn add_curve_entity_to_recipe(
    params: &ParameterSheet,
    recipe: &mut SpatialSketchRecipe,
    ids: &mut RecipeIdAllocator,
    request: &AddSketch3DEntityArgs,
) -> Result<AddSketch3DEntityResult, Error> {
    match request.kind.as_str() {
        k if k == SKETCH3_D_ENTITY_BEND.0.as_ref() => {
            entities_curves::add_bend(params, recipe, ids, request)
        }
        k if is_spline_kind(k) => entities_curves::add_spline(recipe, ids, request),
        k if k == SKETCH3_D_ENTITY_HELICAL.0.as_ref() || k == "helix" => {
            entities_curves::add_helix(params, recipe, ids, request)
        }
        k if k == SKETCH3_D_ENTITY_EQUATION_CURVE.0.as_ref() => {
            entities_curves::add_equation_curve(recipe, ids, request)
        }
        k => Err(unsupported_entity_kind(k)),
    }
}

fn unsupported_entity_kind(k: &str) -> Error {
    Error(format!(
        "sketch3d.addEntity: unsupported kind {k:?} (expected point|line|arc|circle|bend|spline|controlPointSpline|helical|equationCurve)"
    ))
}

fn is_spline_kind(k: &str) -> bool {
    k == SKETCH3_D_ENTITY_SPLINE.0.as_ref() || k == SKETCH3_D_ENTITY_CONTROL_POINT_SPLINE.0.as_ref()
}

fn add_point(
    recipe: &mut SpatialSketchRecipe,
    ids: &mut RecipeIdAllocator,
    request: &AddSketch3DEntityArgs,
) -> Result<AddSketch3DEntityResult, Error> {
    let id = push_new_point(recipe, ids, point3_at(&request.points, 0)?)?;
    Ok(entity_reply(id.0, &request.kind, Some(vec![id.0])))
}

fn require_point_count(
    request: &AddSketch3DEntityArgs,
    kind: &str,
    expected: usize,
) -> Result<(), Error> {
    let count = request
        .points
        .as_deref()
        .map_or(0, <[Option<Vec<f64>>]>::len);
    if count != expected {
        return Err(Error(format!(
            "sketch3d.addEntity: {kind} needs {expected} points, got {count}"
        )));
    }
    Ok(())
}

fn add_line(
    recipe: &mut SpatialSketchRecipe,
    ids: &mut RecipeIdAllocator,
    request: &AddSketch3DEntityArgs,
) -> Result<AddSketch3DEntityResult, Error> {
    require_point_count(request, "line", 2)?;
    let pt_a = push_new_point(recipe, ids, point3_at(&request.points, 0)?)?;
    let pt_b = push_new_point(recipe, ids, point3_at(&request.points, 1)?)?;
    let line_id = alloc_entity_id(ids)?;
    recipe.lines.push(SpatialSketchLine {
        id: line_id,
        endpoints: [pt_a, pt_b],
        construction: request.construction,
    });
    Ok(entity_reply(
        line_id.0,
        &request.kind,
        Some(vec![pt_a.0, pt_b.0]),
    ))
}

pub(super) fn push_new_point(
    recipe: &mut SpatialSketchRecipe,
    ids: &mut RecipeIdAllocator,
    position: [f64; 3],
) -> Result<SketchEntityId, Error> {
    let id = alloc_entity_id(ids)?;
    recipe.points.push(SpatialSketchPoint { id, position });
    Ok(id)
}

fn add_arc(
    recipe: &mut SpatialSketchRecipe,
    ids: &mut RecipeIdAllocator,
    request: &AddSketch3DEntityArgs,
) -> Result<AddSketch3DEntityResult, Error> {
    let [c, s, e] = parse_three_points(request, "arc")?;
    let normal = vec3_opt(&request.axis, "axis", [0.0, 0.0, 1.0])?;
    let [cid, sid, eid, aid] = alloc_four_ids(ids)?;
    let (mut arc, end_pos) =
        SpatialSketchArc::from_center_start_end(aid, cid, sid, eid, c, s, e, normal)
            .map_err(Error)?;
    arc.construction = request.construction;
    push_arc_points(recipe, (cid, c), (sid, s), (eid, end_pos));
    recipe.arcs.push(arc);
    Ok(entity_reply(
        aid.0,
        &request.kind,
        Some(vec![cid.0, sid.0, eid.0]),
    ))
}

fn parse_three_points(request: &AddSketch3DEntityArgs, kind: &str) -> Result<[[f64; 3]; 3], Error> {
    require_point_count(request, kind, 3)?;
    Ok([
        point3_at(&request.points, 0)?,
        point3_at(&request.points, 1)?,
        point3_at(&request.points, 2)?,
    ])
}

fn add_circle(
    params: &ParameterSheet,
    recipe: &mut SpatialSketchRecipe,
    ids: &mut RecipeIdAllocator,
    request: &AddSketch3DEntityArgs,
) -> Result<AddSketch3DEntityResult, Error> {
    require_point_count(request, "circle", 1)?;
    let center = point3_at(&request.points, 0)?;
    let normal = vec3_opt(&request.axis, "axis", [0.0, 0.0, 1.0])?;
    let x_axis = optional_major_axis(request.major_axis.as_deref())?;
    let radius = eval_length_cm(params, "radius", &request.radius)?;
    let cid = alloc_entity_id(ids)?;
    let cons = request.construction;
    let circle = SpatialSketchCircle::from_center_normal_x_axis_radius(
        cid, center, normal, x_axis, radius, cons,
    )
    .map_err(Error)?;
    recipe.circles.push(circle);
    Ok(entity_reply(cid.0, &request.kind, None))
}

fn optional_major_axis(raw: Option<&[f64]>) -> Result<Option<[f64; 3]>, Error> {
    match raw {
        Some(v) if !v.is_empty() => Ok(Some(parse_finite_vec3(v, "majorAxis")?)),
        _ => Ok(None),
    }
}

pub(super) fn entity_reply(
    entity_id: u64,
    kind: &str,
    point_i_ds: Option<Vec<u64>>,
) -> AddSketch3DEntityResult {
    AddSketch3DEntityResult {
        entity_id,
        kind: kind.to_owned(),
        point_i_ds,
    }
}

fn alloc_four_ids(ids: &mut RecipeIdAllocator) -> Result<[SketchEntityId; 4], Error> {
    Ok([
        alloc_entity_id(ids)?,
        alloc_entity_id(ids)?,
        alloc_entity_id(ids)?,
        alloc_entity_id(ids)?,
    ])
}

fn push_arc_points(
    recipe: &mut SpatialSketchRecipe,
    c: (SketchEntityId, [f64; 3]),
    s: (SketchEntityId, [f64; 3]),
    e: (SketchEntityId, [f64; 3]),
) {
    for (id, position) in [c, s, e] {
        recipe.points.push(SpatialSketchPoint { id, position });
    }
}

// SPDX-License-Identifier: GPL-2.0-only
//! Wire handlers for `sketch3d.editHelix`, `sketch3d.include`, and `sketch3d.includeSketch`.

use super::{
    host_context::{SpatialHostGeometry, SpatialIncludeKind, resolve_include_ref},
    model_curves::include_edge_curve,
    *,
};
use crate::{
    spatial_sketch::{
        SpatialSketchHelix, SpatialSketchIncludedCurve, SpatialSketchPoint, SpatialSketchRecipe,
    },
    tolerances::DIRECTION_TOL,
};

pub(super) fn edit_helix(
    sketches: &mut DocumentSketches,
    params: &ParameterSheet,
    raw: &[u8],
) -> Result<Vec<u8>, Error> {
    let request: EditHelixArgs = decode_args(METHOD_SKETCH3_D_EDIT_HELIX, raw)?;
    let (cw_present, start_angle) = parse_edit_helix_extras(raw)?;
    let mut recipe = spatial_at(sketches, request.sketch_index)?.recipe();
    let mode = validate_helix_mode(&request.mode)?;
    let helix = find_helix_mut(&mut recipe.helices, &request)?;
    apply_helix_dimensions(params, helix, &request, mode)?;
    apply_helix_orientation(params, helix, &request, cw_present, start_angle.as_ref())?;
    helix.validate().map_err(Error)?;
    let view = build_helix_view(helix, &request, mode);
    let updated = SpatialSketch::from_recipe(&recipe).map_err(Error)?;
    sketches.replace_spatial(updated).map_err(api_err)?;
    encode_reply(&view)
}

fn parse_edit_helix_extras(raw: &[u8]) -> Result<(bool, Option<serde_json::Value>), Error> {
    if raw.is_empty() {
        return Ok((false, None));
    }
    let value: serde_json::Value =
        serde_json::from_slice(raw).map_err(|e| Error(format!("sketch3d.editHelix: {e}")))?;
    Ok((
        value.get("clockwise").is_some(),
        value.get("startAngle").cloned(),
    ))
}

fn find_helix_mut<'a>(
    helices: &'a mut [SpatialSketchHelix],
    request: &EditHelixArgs,
) -> Result<&'a mut SpatialSketchHelix, Error> {
    helices
        .iter_mut()
        .find(|h| h.id.0 == request.entity)
        .ok_or_else(|| {
            Error(format!(
                "sketch3d.editHelix: entity {} is not a helix in 3D sketch {}",
                request.entity, request.sketch_index
            ))
        })
}

fn validate_helix_mode(raw: &str) -> Result<&str, Error> {
    match raw {
        "" => Ok("pitchRevolution"),
        "pitchRevolution" | "pitchHeight" | "revolutionHeight" | "spiral" => Ok(raw),
        other => Err(Error(format!(
            "sketch3d.editHelix: unknown helix mode {other:?} (expected pitchRevolution|pitchHeight|revolutionHeight|spiral)"
        ))),
    }
}

fn apply_helix_dimensions(
    params: &ParameterSheet,
    helix: &mut SpatialSketchHelix,
    request: &EditHelixArgs,
    mode: &str,
) -> Result<(), Error> {
    if !request.pitch.trim().is_empty() {
        helix.pitch = eval_length_cm(params, "pitch", &request.pitch)?;
    }
    if request.revolutions > 0.0 {
        helix.revolutions = request.revolutions;
    }
    if !request.height.trim().is_empty() {
        let h = eval_length_cm(params, "height", &request.height)?;
        apply_helix_height(helix, h, mode, request.revolutions)?;
    }
    Ok(())
}

fn apply_helix_height(
    helix: &mut SpatialSketchHelix,
    height_cm: f64,
    mode: &str,
    requested_revs: f64,
) -> Result<(), Error> {
    if height_cm <= 0.0 {
        let msg = format!("sketch3d.editHelix: height {height_cm} must be positive (expected > 0)");
        return Err(Error(msg));
    }
    match mode {
        "pitchHeight" => helix.revolutions = height_cm / helix.pitch.max(DIRECTION_TOL),
        "revolutionHeight" => helix.pitch = height_cm / helix.revolutions.max(DIRECTION_TOL),
        _ if requested_revs == 0.0 && helix.pitch > 0.0 => {
            helix.revolutions = height_cm / helix.pitch;
        }
        _ => {}
    }
    Ok(())
}

fn apply_helix_orientation(
    params: &ParameterSheet,
    helix: &mut SpatialSketchHelix,
    request: &EditHelixArgs,
    cw_present: bool,
    start_angle: Option<&serde_json::Value>,
) -> Result<(), Error> {
    if !request.taper.trim().is_empty() {
        helix.taper_radians = eval_angle_rad(params, "taper", &request.taper)?;
    }
    if cw_present || request.clockwise {
        helix.clockwise = request.clockwise;
    }
    if let Some(raw) = start_angle
        && let Some(rad) = eval_start_angle_extra(params, raw)?
    {
        helix.start_angle_radians = rad;
    }
    Ok(())
}

fn eval_start_angle_extra(
    params: &ParameterSheet,
    raw: &serde_json::Value,
) -> Result<Option<f64>, Error> {
    use serde_json::Value as Jv;
    match raw {
        Jv::Null => Ok(None),
        Jv::Number(n) => parse_finite_angle(raw, n),
        Jv::String(s) if s.trim().is_empty() => Ok(None),
        Jv::String(s) => eval_angle_rad(params, "startAngle", s).map(Some),
        other => Err(Error(format!(
            "sketch3d.editHelix startAngle {other}: expected angle expression"
        ))),
    }
}

fn parse_finite_angle(
    raw: &serde_json::Value,
    n: &serde_json::Number,
) -> Result<Option<f64>, Error> {
    n.as_f64()
        .filter(|v| v.is_finite())
        .map(Some)
        .ok_or_else(|| {
            Error(format!(
                "sketch3d.editHelix startAngle {raw}: expected finite radians"
            ))
        })
}

fn build_helix_view(
    helix: &SpatialSketchHelix,
    request: &EditHelixArgs,
    mode: &str,
) -> HelixDefinitionView {
    HelixDefinitionView {
        shape_kind: mode.into(),
        variable: request.rows.as_ref().is_some_and(|rows| !rows.is_empty()),
        pitch: helix.pitch,
        height: helix.pitch * helix.revolutions,
        revolutions: helix.revolutions,
        taper: helix.taper_radians,
        clockwise: helix.clockwise,
        rows: request.rows.clone(),
        start: request.start.clone(),
        end: request.end.clone(),
    }
}

pub(super) fn include(
    sketches: &mut DocumentSketches,
    ids: &mut RecipeIdAllocator,
    host: &SpatialHostGeometry,
    request: IncludeSketch3DArgs,
) -> Result<Vec<u8>, Error> {
    let mut recipe = spatial_at(sketches, request.sketch_index)?.recipe();
    let (mut created, mut healthy) = (Vec::new(), true);
    for reference in request.refs.as_deref().unwrap_or_default() {
        match push_included_ref(&mut recipe, ids, host, reference)? {
            Some(id) => created.push(id),
            None => healthy = false,
        }
    }
    commit_if_nonempty(sketches, &recipe, &created)?;
    let created = (!created.is_empty()).then_some(created);
    encode_reply(&IncludeSketch3DResult { created, healthy })
}

fn push_included_ref(
    recipe: &mut SpatialSketchRecipe,
    ids: &mut RecipeIdAllocator,
    host: &SpatialHostGeometry,
    reference: &str,
) -> Result<Option<u64>, Error> {
    match resolve_include_ref(reference, host) {
        Some(SpatialIncludeKind::Point(pos)) => Ok(Some(push_new_point(recipe, ids, pos)?.0)),
        Some(SpatialIncludeKind::Segment(a, b)) => {
            let key = reference.as_bytes().to_vec();
            Ok(Some(push_included_segment(recipe, ids, [a, b], key, true)?))
        }
        Some(SpatialIncludeKind::Curve(curve)) => {
            include_edge_curve(recipe, ids, curve, reference).map(Some)
        }
        None => Ok(None),
    }
}

fn push_included_segment(
    recipe: &mut SpatialSketchRecipe,
    ids: &mut RecipeIdAllocator,
    [a, b]: [[f64; 3]; 2],
    source_edge_key: Vec<u8>,
    construction: bool,
) -> Result<u64, Error> {
    let endpoints = [
        push_new_point(recipe, ids, a)?,
        push_new_point(recipe, ids, b)?,
    ];
    let id = alloc_entity_id(ids)?;
    recipe.included_curves.push(build_included_curve(
        (id, endpoints, construction),
        vec![a, b],
        source_edge_key,
    ));
    Ok(id.0)
}

fn build_included_curve(
    (id, endpoints, construction): (SketchEntityId, [SketchEntityId; 2], bool),
    samples: Vec<[f64; 3]>,
    source_edge_key: Vec<u8>,
) -> SpatialSketchIncludedCurve {
    SpatialSketchIncludedCurve {
        id,
        endpoints,
        samples,
        source_edge_key,
        link_broken: false,
        construction,
    }
}

pub(super) fn include_sketch(
    sketches: &mut DocumentSketches,
    ids: &mut RecipeIdAllocator,
    request: IncludeSketch2DArgs,
) -> Result<Vec<u8>, Error> {
    let entity_ids = request.entity_i_ds.unwrap_or_default();
    let mut recipe = spatial_at(sketches, request.sketch_index)?.recipe();
    let source = resolve_source_2d(sketches, request.source_sketch_index)?;
    let (created, healthy) = include_2d_entities(&source, &mut recipe, ids, &entity_ids)?;
    commit_if_nonempty(sketches, &recipe, &created)?;
    encode_reply(&IncludeSketch3DResult {
        created: (!created.is_empty()).then_some(created),
        healthy,
    })
}

fn resolve_source_2d(
    sketches: &DocumentSketches,
    index: i64,
) -> Result<crate::document_sketch::PlacedSketch, Error> {
    let idx = usize::try_from(index)
        .ok()
        .filter(|&i| i < sketches.sketches().len())
        .ok_or_else(|| {
            Error(format!(
                "source 2D sketch index {index} out of range (part has {} 2D sketches)",
                sketches.sketches().len()
            ))
        })?;
    Ok(sketches.sketches()[idx].clone())
}

fn include_2d_entities(
    source: &crate::document_sketch::PlacedSketch,
    recipe: &mut SpatialSketchRecipe,
    ids: &mut RecipeIdAllocator,
    entity_ids: &[u64],
) -> Result<(Vec<u64>, bool), Error> {
    let mut created = Vec::new();
    let mut healthy = true;
    for &raw_id in entity_ids {
        if let Some(id) = include_one_2d_entity(source, recipe, ids, raw_id)? {
            created.push(id);
        } else {
            healthy = false;
        }
    }
    Ok((created, healthy))
}

fn include_one_2d_entity(
    source: &crate::document_sketch::PlacedSketch,
    recipe: &mut SpatialSketchRecipe,
    ids: &mut RecipeIdAllocator,
    raw_id: u64,
) -> Result<Option<u64>, Error> {
    let geom = source.geometry();
    let plane = source.plane(None).map_err(api_err)?;
    let sid = SketchEntityId(raw_id);
    if let Ok(pt) = geom.point(sid) {
        let id = alloc_entity_id(ids)?;
        let position = plane.to_model(pt.position).map_err(api_err)?;
        recipe.points.push(SpatialSketchPoint { id, position });
        return Ok(Some(id.0));
    }
    if let Some(id) = include_one_2d_circle(source, &plane, recipe, ids, sid)? {
        return Ok(Some(id));
    }
    include_one_2d_line(source, &plane, recipe, ids, sid)
}

fn include_one_2d_circle(
    source: &crate::document_sketch::PlacedSketch,
    plane: &crate::sketch::SketchPlane,
    recipe: &mut SpatialSketchRecipe,
    ids: &mut RecipeIdAllocator,
    sid: SketchEntityId,
) -> Result<Option<u64>, Error> {
    let geom = source.geometry();
    let Some(c) = geom.circles().iter().find(|c| c.id == sid) else {
        return Ok(None);
    };
    let center = plane_model_point(geom, plane, c.center)?;
    let cid = alloc_entity_id(ids)?;
    let circle = build_included_circle(cid, center, plane, c.radius)?;
    recipe.circles.push(circle);
    Ok(Some(cid.0))
}

fn build_included_circle(
    cid: SketchEntityId,
    center: [f64; 3],
    plane: &crate::sketch::SketchPlane,
    radius: f64,
) -> Result<crate::spatial_sketch::SpatialSketchCircle, Error> {
    crate::spatial_sketch::SpatialSketchCircle::from_center_normal_x_axis_radius(
        cid,
        center,
        plane.normal(),
        Some(plane.recipe().x_axis),
        radius,
        false,
    )
    .map_err(Error)
}

fn include_one_2d_line(
    source: &crate::document_sketch::PlacedSketch,
    plane: &crate::sketch::SketchPlane,
    recipe: &mut SpatialSketchRecipe,
    ids: &mut RecipeIdAllocator,
    sid: SketchEntityId,
) -> Result<Option<u64>, Error> {
    let geom = source.geometry();
    let Some(line) = geom.lines().iter().find(|l| l.id == sid) else {
        return Ok(None);
    };
    let a = plane_model_point(geom, plane, line.endpoints[0])?;
    let b = plane_model_point(geom, plane, line.endpoints[1])?;
    let key = format!("sketch2d:{}:{}", source.id().0, sid.0).into_bytes();
    let cons = geom.is_construction(sid).unwrap_or(false);
    Ok(Some(push_included_segment(recipe, ids, [a, b], key, cons)?))
}

fn plane_model_point(
    geom: &crate::sketch::Sketch2D,
    plane: &crate::sketch::SketchPlane,
    id: SketchEntityId,
) -> Result<[f64; 3], Error> {
    plane
        .to_model(geom.point(id).map_err(api_err)?.position)
        .map_err(api_err)
}

fn commit_if_nonempty(
    sketches: &mut DocumentSketches,
    recipe: &SpatialSketchRecipe,
    created: &[u64],
) -> Result<(), Error> {
    if created.is_empty() {
        return Ok(());
    }
    let updated = SpatialSketch::from_recipe(recipe).map_err(Error)?;
    sketches.replace_spatial(updated).map_err(api_err)
}

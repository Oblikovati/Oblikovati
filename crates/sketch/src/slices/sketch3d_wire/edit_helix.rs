// SPDX-License-Identifier: GPL-2.0-only
//! Wire handler for `sketch3d.editHelix` (#4405).

use super::*;
use crate::{
    spatial_sketch::{HelixRow, SpatialSketchHelix, SpatialSketchRecipe},
    tolerances::DIRECTION_TOL,
};

pub(in super::super) fn edit_helix(
    sketches: &mut DocumentSketches,
    params: &ParameterSheet,
    raw: &[u8],
) -> Result<Vec<u8>, Error> {
    let request: EditHelixArgs = decode_args(METHOD_SKETCH3_D_EDIT_HELIX, raw)?;
    let (cw_present, start_angle) = parse_edit_helix_extras(raw)?;
    let mut recipe = spatial_at(sketches, request.sketch_index)?.recipe();
    let helix = find_helix_mut(&mut recipe.helices, &request)?;
    apply_helix_sizes(params, helix, &request)?;
    apply_helix_ends(params, helix, &request)?;
    apply_helix_orientation(params, helix, &request, cw_present, start_angle.as_ref())?;
    helix.validate().map_err(Error)?;
    let view = build_helix_view(helix);
    let helix = helix.clone();
    move_helix_ends(&mut recipe, &helix)?;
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
        "pitchRevolution" | "pitchHeight" | "revolutionHeight" => Ok(raw),
        "spiral" => Err(Error(
            "sketch3d.editHelix: helix mode \"spiral\" has no pitch (expected pitchRevolution|pitchHeight|revolutionHeight)".into(),
        )),
        other => Err(Error(format!(
            "sketch3d.editHelix: unknown helix mode {other:?} (expected pitchRevolution|pitchHeight|revolutionHeight)"
        ))),
    }
}

/// Rows replace the constant sizes, and constant sizes replace the rows.
fn apply_helix_sizes(
    params: &ParameterSheet,
    helix: &mut SpatialSketchHelix,
    request: &EditHelixArgs,
) -> Result<(), Error> {
    let mode = validate_helix_mode(&request.mode)?;
    if let Some(rows) = request.rows.as_deref().filter(|rows| !rows.is_empty()) {
        let texts = [&request.pitch, &request.height, &request.taper];
        let constant = (texts, request.revolutions);
        let rows = helix_rows::read_rows(params, &request.mode, rows, constant)?;
        apply_helix_rows(helix, rows);
        return Ok(());
    }
    let is_given = |text: &String| !text.trim().is_empty();
    if is_given(&request.pitch) || is_given(&request.height) || request.revolutions != 0.0 {
        helix.variation.rows.clear();
    }
    apply_helix_dimensions(params, helix, request, mode)
}

fn apply_helix_rows(helix: &mut SpatialSketchHelix, rows: Vec<HelixRow>) {
    let (first, last) = (rows[0], rows[rows.len() - 1]);
    (helix.diameter, helix.pitch) = (first.diameter, first.pitch);
    (helix.revolutions, helix.taper_radians) = (last.revolution, 0.0);
    helix.variation.rows = rows;
}

/// An end that is not in the request stays.
fn apply_helix_ends(
    params: &ParameterSheet,
    helix: &mut SpatialSketchHelix,
    request: &EditHelixArgs,
) -> Result<(), Error> {
    if let Some(start) = &request.start {
        helix.variation.start = helix_rows::read_end(params, "start", start)?;
    }
    if let Some(end) = &request.end {
        helix.variation.end = helix_rows::read_end(params, "end", end)?;
    }
    Ok(())
}

/// The end points of the curve go with it. They stayed at the ends of the earlier curve (#4405).
fn move_helix_ends(
    recipe: &mut SpatialSketchRecipe,
    helix: &SpatialSketchHelix,
) -> Result<(), Error> {
    for (id, at_end) in helix.endpoints.iter().flatten().zip([false, true]) {
        let (position, _) = helix.endpoint(at_end).map_err(Error)?;
        if let Some(point) = recipe.points.iter_mut().find(|point| point.id == *id) {
            point.position = position;
        }
    }
    Ok(())
}

fn apply_helix_dimensions(
    params: &ParameterSheet,
    helix: &mut SpatialSketchHelix,
    request: &EditHelixArgs,
    mode: &str,
) -> Result<(), Error> {
    let growth = growth_per_turn(helix);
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
    apply_helix_taper(params, helix, request, growth)
}

/// The change of the radius in one turn, in cm. The contract has this length, and the sketch has
/// the angle of the cone.
fn growth_per_turn(helix: &SpatialSketchHelix) -> f64 {
    helix.pitch * helix.taper_radians.tan()
}

/// The taper has the same meaning as in `sketch3d.addEntity`: a length for each turn. It was an
/// angle here (#4405). A request without a taper keeps the `growth`, also with a new pitch.
fn apply_helix_taper(
    params: &ParameterSheet,
    helix: &mut SpatialSketchHelix,
    request: &EditHelixArgs,
    growth: f64,
) -> Result<(), Error> {
    if !request.taper.trim().is_empty() {
        helix.taper_radians = super::eval_helix_taper(params, &request.taper, helix.pitch)?;
    } else if growth != 0.0 && growth_per_turn(helix) != growth {
        helix.taper_radians = (growth / helix.pitch).atan();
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

/// The stored shape. The sketch keeps the pitch and the turns, not the mode that gave them.
fn build_helix_view(helix: &SpatialSketchHelix) -> HelixDefinitionView {
    HelixDefinitionView {
        shape_kind: "pitchRevolution".into(),
        variable: !helix.variation.rows.is_empty(),
        pitch: helix.pitch,
        height: helix.rise_at(helix.turns()),
        revolutions: helix.revolutions,
        taper: growth_per_turn(helix),
        clockwise: helix.clockwise,
        rows: helix_rows::shown_rows(helix),
        start: helix_rows::shown_end(helix.variation.start),
        end: helix_rows::shown_end(helix.variation.end),
    }
}

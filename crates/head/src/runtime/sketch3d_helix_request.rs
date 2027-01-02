// SPDX-License-Identifier: GPL-2.0-only
//! The request that OK of Helical Curve sends: the clicked axis and the sizes of the panel (#4430).

use super::{
    assembly_panels_helpers::{
        spec_choice, spec_qty_expr, spec_scalar_cm, spec_scalar_raw, spec_text, spec_toggle,
    },
    sketch3d_helix_rows::{helix_end, helix_rows},
    sketch3d_panels_helpers::Sketch3DPicks,
};
use oblikovati_api::{types::SKETCH3_D_ENTITY_HELICAL, wire::AddSketch3DEntityArgs};
use oblikovati_command_core::PropertyPanelSpec;

/// The helix that the panel and the clicked points give. Definition selects the two sizes that
/// the request has; the host calculates the third one from them.
///
/// # Example
/// `build_helix_entity_args(0, spec, &picks)?.mode == "pitchHeight"`
pub(super) fn build_helix_entity_args(
    sid: i64,
    spec: &PropertyPanelSpec,
    picks: &Sketch3DPicks<'_>,
) -> Result<AddSketch3DEntityArgs, String> {
    let (points, axis) = helix_placement(picks)?;
    let sizes = helix_rows(spec)?.map_or_else(|| helix_sizes(spec), Ok)?;
    Ok(AddSketch3DEntityArgs {
        sketch_index: sid,
        kind: SKETCH3_D_ENTITY_HELICAL.0.as_ref().into(),
        points: Some(points),
        axis: Some(axis),
        start: helix_end(spec, "start"),
        end: helix_end(spec, "end"),
        clockwise: spec_toggle(spec, "clockwise", false),
        ..sizes
    })
}

/// The mode with its sizes. A disabled field is not in the request, because its value is not the
/// size of the curve.
fn helix_sizes(spec: &PropertyPanelSpec) -> Result<AddSketch3DEntityArgs, String> {
    let mode = chosen_mode(spec)?;
    let mut sizes = AddSketch3DEntityArgs {
        mode: mode.into(),
        radius: helix_radius(spec)?,
        ..Default::default()
    };
    if mode != "revolutionHeight" {
        sizes.pitch = spec_qty_expr(spec, "pitch", "10 mm");
    }
    if matches!(mode, "pitchHeight" | "revolutionHeight") {
        positive_value("height", spec_scalar_cm(spec, "height")?)?;
        sizes.height = spec_qty_expr(spec, "height", "10 mm");
    }
    if mode != "pitchHeight" {
        sizes.revolutions = parse_helix_revolutions(spec)?;
    }
    sizes.taper = growth_per_turn(spec, &sizes)?;
    Ok(sizes)
}

fn helix_radius(spec: &PropertyPanelSpec) -> Result<String, String> {
    let diameter = positive_value("diameter", spec_scalar_cm(spec, "diameter")?)?;
    Ok(format!("{} cm", diameter * 0.5))
}

/// The panel has the angle of the cone; the request has the growth of the radius in one turn.
/// A cylinder has no growth, and its pitch can be an expression that only the host can read.
fn growth_per_turn(
    spec: &PropertyPanelSpec,
    sizes: &AddSketch3DEntityArgs,
) -> Result<String, String> {
    let angle = spec_scalar_raw(spec, "taper")?.to_radians();
    if angle == 0.0 || sizes.mode == "spiral" {
        return Ok(String::new());
    }
    let pitch = match sizes.mode.as_str() {
        "revolutionHeight" => spec_scalar_cm(spec, "height")? / sizes.revolutions,
        _ => spec_scalar_cm(spec, "pitch")?,
    };
    Ok(format!("{} cm", pitch * angle.tan()))
}

/// The mode of the request that Definition selects.
pub(super) fn chosen_mode(spec: &PropertyPanelSpec) -> Result<&'static str, String> {
    match spec_choice(spec, "mode", "Pitch and Revolution").as_str() {
        "Pitch and Revolution" => Ok("pitchRevolution"),
        "Pitch and Height" => Ok("pitchHeight"),
        "Revolution and Height" => Ok("revolutionHeight"),
        "Spiral" => Ok("spiral"),
        other => Err(format!(
            "Helical Curve definition: got {other:?} (expected an item of the list Definition)"
        )),
    }
}

type HelixPlacement = (Vec<Option<Vec<f64>>>, Vec<f64>);

/// The start of the axis with the start side of the curve, and the direction of the axis. The
/// curve went along Z from the last click, thus it was not at the clicked axis (#4430).
fn helix_placement(picks: &Sketch3DPicks<'_>) -> Result<HelixPlacement, String> {
    let clicked: Vec<[f64; 3]> = picks
        .for_selector("points")
        .iter()
        .map(|(at, _)| *at)
        .collect();
    let (origin, rest) = clicked
        .split_first()
        .ok_or("Helical Curve: got 0 points (expected the start of the axis)")?;
    let axis = rest.first().map_or([0.0, 0.0, 1.0], |end| {
        std::array::from_fn(|at| end[at] - origin[at])
    });
    let points = [Some(origin), rest.get(1)].into_iter().flatten();
    Ok((points.map(|at| Some(at.to_vec())).collect(), axis.to_vec()))
}

fn parse_helix_revolutions(spec: &PropertyPanelSpec) -> Result<f64, String> {
    let typed = spec_text(spec, "revolutions");
    let turns = typed.trim().parse::<f64>().map_err(|_| {
        format!("Helical Curve revolutions: invalid value {typed:?} (expected a number > 0)")
    })?;
    positive_value("revolutions", turns)
}

fn positive_value(field: &str, value: f64) -> Result<f64, String> {
    (value.is_finite() && value > 0.0)
        .then_some(value)
        .ok_or_else(|| {
            format!("Helical Curve {field}: invalid value {value} (expected finite > 0)")
        })
}

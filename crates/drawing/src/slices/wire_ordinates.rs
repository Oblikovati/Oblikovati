// SPDX-License-Identifier: GPL-2.0-only
//! `drawingDimensions.addOrdinate`: an origin and one label for each point (#4434).

use super::{
    followed_ordinates::shown_ordinates,
    wire::{decode_json, encode_json, wire_err},
    wire_dimensions::{DimensionTarget, safe_scale},
    wire_dimensions_fmt::{extract_point_pairs, ordinate_to_info},
    wire_edge_picks::PickedPlace,
};
use crate::{
    model::{
        DrawingDocument, DrawingOrdinateAxis, DrawingOrdinateDimension, DrawingOrdinateOrigin,
    },
    models::DrawingModels,
};
use oblikovati_api::wire::{
    AddOrdinateDimensionsArgs, DimensionSetResult, METHOD_DRAWING_DIMENSIONS_ADD_ORDINATE,
};
use oblikovati_foundation::DomainError;

/// The space between the points and the row of the labels.
const ROW_GAP_MM: f64 = 8.0;

pub(super) fn handle_add_ordinate(
    doc: &mut DrawingDocument,
    models: &DrawingModels<'_>,
    json: &str,
) -> Result<String, DomainError> {
    let args: AddOrdinateDimensionsArgs =
        decode_json(METHOD_DRAWING_DIMENSIONS_ADD_ORDINATE, json)?;
    let sheet = doc.active_sheet();
    let refused = |cause| wire_err("addOrdinate", cause);
    let (origin, members) = ordinate_set(doc, models, &args)?;
    let origin_name = doc.add_ordinate_origin(sheet, origin).map_err(refused)?;
    let set_id = doc.next_ordinate_set_id(sheet);
    let mut names = Vec::with_capacity(members.len());
    for mut member in members {
        member.origin_name.clone_from(&origin_name);
        member.ordinate_set_id = Some(set_id.clone());
        let added = doc.add_ordinate_dimension(sheet, member);
        names.push(added.map_err(refused)?);
    }
    let (doc, _) = shown_ordinates(doc, sheet, models);
    let mut shown = doc.ordinate_dimensions_on_sheet(sheet);
    shown.retain(|own| names.contains(&own.name));
    let shown = shown.into_iter().map(|own| ordinate_to_info(&doc, own));
    encode_json(&DimensionSetResult {
        dimensions: Some(shown.collect()),
    })
}

/// The origin and the members, without their names; all labels are in one row.
fn ordinate_set(
    doc: &DrawingDocument,
    models: &DrawingModels<'_>,
    args: &AddOrdinateDimensionsArgs,
) -> Result<(DrawingOrdinateOrigin, Vec<DrawingOrdinateDimension>), DomainError> {
    let target = DimensionTarget::find(doc, models, &args.view_name)?;
    let datum = parse_datum_point(args.datum.as_deref())?;
    let (datum, datum_on) = target.picked(datum, &args.datum_edge_key)?;
    let points = extract_point_pairs(args.points.as_deref().unwrap_or_default())?;
    let points = target.picked_all(&points, args.edge_keys.as_deref())?;
    let axis = parse_ordinate_axis(&args.axis);
    let along = usize::from(axis == DrawingOrdinateAxis::Vertical);
    let across = points.iter().map(|(point, _)| point[1 - along]);
    let row = across.fold(datum[1 - along], f64::max) + ROW_GAP_MM;
    let view = target.view.name.as_str();
    let mut origin = DrawingOrdinateOrigin::new("", view, datum);
    origin.on = datum_on;
    let member = |(point, on): PickedPlace| {
        let delta = (point[along] - datum[along]) / safe_scale(target.view.scale);
        let mut text = [row; 2];
        text[along] = point[along];
        let mut own = DrawingOrdinateDimension::new("", view, "", axis, point, text, delta.abs());
        own.signed_delta_mm = Some(delta);
        own.on = on;
        own
    };
    Ok((origin, points.into_iter().map(member).collect()))
}

fn parse_datum_point(raw: Option<&[f64]>) -> Result<[f64; 2], DomainError> {
    let vals = raw.unwrap_or_default();
    if vals.len() < 2 {
        return Err(wire_err("addOrdinate", "datum [x, y] coordinates"));
    }
    Ok([vals[0], vals[1]])
}

fn parse_ordinate_axis(raw: &str) -> DrawingOrdinateAxis {
    match raw.trim().to_ascii_lowercase().as_str() {
        "vertical" | "y" => DrawingOrdinateAxis::Vertical,
        _ => DrawingOrdinateAxis::Horizontal,
    }
}

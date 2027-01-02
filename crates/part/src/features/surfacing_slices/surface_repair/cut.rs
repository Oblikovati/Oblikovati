// SPDX-License-Identifier: GPL-2.0-only
//! Mesh Cut: one feature for each of the two regions beside a curve on the mesh (#4405).
use super::{
    super::{
        curve_input::{followed_curves, shown_curve},
        source_args::SourceArgs,
    },
    KIND_EDIT_MESH,
};
use crate::{
    feature::surfacing_feature::{BOTH_PIECES, MeshToolInputs, SurfacingGeometryRef},
    features::{
        panel_input::{PanelInput, PanelRequest, point_of_text, point_text},
        spec::prelude::*,
        wire_helpers::wire_err,
    },
    vec3,
};
use serde_json::{Value, json};

pub(super) const CUT: &str = "cut";
pub(super) const CURVE: &str = "curve";
pub(super) const PIECE: &str = "piece";
pub(super) const KEEP_HISTORY: &str = "keepHistory";
pub(super) const KEEP_ORIGINAL: &str = "keepOriginal";
/// The direction of a curve that is not on the mesh. The panel keeps it for an edit, without a
/// control.
pub(super) const DIRECTION: &str = "direction";
pub(super) const KEYS: &[&str] = &[CURVE, DIRECTION, PIECE, KEEP_HISTORY, KEEP_ORIGINAL];

/// The text after the number of a region whose source stays in the part.
const KEEPS_SOURCE: &str = "keep";

/// The curve and the region of a cut, and the reference that the cut follows. A cut without a
/// history has no reference, thus it stays when the curve moves.
pub(super) fn cut_inputs(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    source: SourceArgs<'_>,
) -> Result<(MeshToolInputs, Vec<SurfacingGeometryRef>), DomainError> {
    let (curve, refs) = followed_curves(doc, eval, source, (CURVE, &[]))?;
    let inputs = MeshToolInputs {
        curve: Some(curve),
        direction: way_of(source)?,
        piece: source.count(PIECE, BOTH_PIECES)?,
        ..Default::default()
    };
    Ok(match source.switch(KEEP_HISTORY, true)? {
        true => (inputs, refs.sketch_curve_refs),
        false => (inputs, Vec::new()),
    })
}

fn way_of(source: SourceArgs<'_>) -> Result<Option<[f64; 3]>, DomainError> {
    let way = source.vector(DIRECTION)?;
    match way {
        Some(given) if vec3::norm(given) <= 0.0 => Err(wire_err(
            format!("{} {given:?}", source.label(DIRECTION)),
            "a direction with a length of more than 0",
        )),
        _ => Ok(way),
    }
}

/// The feature with its source as a separate body when the request asks for it. The first of the
/// two regions keeps the source, and the second one takes its place.
pub(super) fn with_source(
    source: SourceArgs<'_>,
    (name, made): (String, PartFeatureDefinition),
) -> Result<(String, PartFeatureDefinition), DomainError> {
    let keeps = source.switch(KEEP_ORIGINAL, false)?;
    let PartFeatureDefinition::Surfacing(made) = made else {
        return Ok((name, made));
    };
    let made = made.with_kept_source(keeps);
    Ok((name, PartFeatureDefinition::Surfacing(Box::new(made))))
}

/// Two features for a new cut. An edit makes the one region of its feature again.
pub(super) fn cut_request(
    input: &mut PanelInput<'_>,
    surface: Value,
) -> Result<PanelRequest, DomainError> {
    input.single_pick(CURVE)?;
    let args = json!({
        "operation": CUT,
        "surface": surface,
        CURVE: input.curves(CURVE)?.remove(0),
        KEEP_HISTORY: input.toggle(KEEP_HISTORY)?,
        DIRECTION: input.note(DIRECTION)?.and_then(|text| point_of_text(&text)),
    });
    Ok(match own_piece(input)? {
        None => region(&args, 0, true).and(vec![region(&args, 1, false)]),
        Some((piece, keeps)) => region(&args, piece, keeps),
    })
}

/// The part that the edited feature keeps, and whether its source stays. A new feature has none.
pub(super) fn own_piece(input: &mut PanelInput<'_>) -> Result<Option<(usize, bool)>, DomainError> {
    let Some(own) = input.note(PIECE)? else {
        return Ok(None);
    };
    let (piece, kept) = own.split_once(' ').unwrap_or((&own, ""));
    let piece = piece.parse().map_err(|cause| input.refuse(PIECE, cause))?;
    Ok(Some((piece, kept == KEEPS_SOURCE)))
}

fn region(args: &Value, piece: usize, keeps: bool) -> PanelRequest {
    let mut args = args.clone();
    args[PIECE] = json!(piece);
    args[KEEP_ORIGINAL] = json!(keeps);
    PanelRequest::feature(KIND_EDIT_MESH, args)
}

/// The curve, the history, and the region of a cut that exists.
pub(super) fn shown(def: &PartFeatureDefinition, inputs: &MeshToolInputs) -> InitialPanelValues {
    let PartFeatureDefinition::Surfacing(made) = def else {
        return InitialPanelValues::new();
    };
    let follows = !made.input_refs().sketch_curve_refs.is_empty();
    let mut shown = panel_map([
        (CURVE, shown_curve(def, 0)),
        (KEEP_HISTORY, PanelValue::Toggle(follows)),
    ]);
    shown.extend(shown_piece(def, inputs));
    let way = inputs.direction.map(point_text);
    shown.extend(way.map(|text| (DIRECTION.to_owned(), PanelValue::Text(text))));
    shown
}

/// The part that a feature keeps, in the form that [`own_piece`] reads.
pub(super) fn shown_piece(
    def: &PartFeatureDefinition,
    inputs: &MeshToolInputs,
) -> InitialPanelValues {
    let PartFeatureDefinition::Surfacing(made) = def else {
        return InitialPanelValues::new();
    };
    let source = match made.replaced_source() {
        None => KEEPS_SOURCE,
        Some(_) => "replace",
    };
    let own = format!("{} {source}", inputs.piece);
    panel_map([(PIECE, PanelValue::Text(own))])
}

#[cfg(test)]
#[path = "cut_tests.rs"]
mod tests;

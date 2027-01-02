// SPDX-License-Identifier: GPL-2.0-only
//! The panel of the surface offset with a distance for each corner.
use super::{
    super::{
        SurfacingSliceConfig,
        panel_parts::{operation, quantity, shown_surfaces, surfaces},
        surfacing_slice_spec,
    },
    CORNER_FIELDS, CORNER_LABELS, CORNERS,
    edit::{offset_edit, offset_scalars},
};
use crate::{
    eval::PartEvaluationService,
    feature::surfacing_feature::{SurfacingOperation, surface_and_trim},
    features::{
        panel_input::{PanelInput, PanelRequest},
        spec::{open_section, prelude::*},
        wire_surfacing_refs::{live_sources, resolve_canonical_surface},
    },
    surfacing::advanced_ops::TRIMMED_SOURCE,
};
use oblikovati_api::wire::featureargs::KIND_SURFACE_OFFSET;
use serde_json::json;

const COMMAND: &str = "Surface.VariableOffset";

/// The panel field of a corner distance, from the place of that distance in the arguments.
///
/// Example: `assert_eq!(corner_field("cornerDistances/0"), Some("corner1"));`
pub(in super::super) fn corner_field(place: &str) -> Option<&'static str> {
    let index = place.strip_prefix(CORNERS)?.strip_prefix('/')?;
    CORNER_FIELDS.get(index.parse::<usize>().ok()?).copied()
}

const fn corner(index: usize) -> FieldBlueprint {
    let (id, label) = (CORNER_FIELDS[index], CORNER_LABELS[index]);
    quantity(id, label, Dimension::Length, "5 mm")
}

const FIELDS: &[FieldBlueprint] = &[
    surfaces("Surface", 1, 1),
    corner(0),
    corner(1),
    corner(2),
    corner(3),
];

pub(crate) const VARIABLE_OFFSET_SPEC: PartSliceSpec = surfacing_slice_spec(SurfacingSliceConfig {
    command_id: COMMAND,
    label: "Variable Surface Offset",
    tab: "Surface",
    category: "Modify",
    alias: "VSOFF",
    primary_word: "VARSURFOFFSET",
    aliases: &[],
    syntax: "VARSURFOFFSET <surface> <corner distances>",
    prompt: "Select an untrimmed surface and its corner distances",
    options: &[],
    button_style: SMALL_ICON_BUTTON,
    min_picks: 1,
    sections: &[open_section(
        "variable_surface_offset",
        "Variable Surface Offset",
        FIELDS,
    )],
    primary_quantity_id: Some(CORNER_FIELDS[0]),
    require_positive_primary: false,
    hydrate_edit: hydrate,
    scalars: offset_scalars,
    apply_edit: offset_edit,
    panel_request: request,
});

fn request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let mut distances = Vec::new();
    for field in CORNER_FIELDS {
        distances.push(input.expression(field)?);
    }
    let args = json!({
        "surfaceKeys": input.surfaces("surfaces")?,
        "distance": "0 mm",
        (CORNERS): distances,
    });
    Ok(PanelRequest::feature(KIND_SURFACE_OFFSET, args))
}

fn hydrate(def: &PartFeatureDefinition, _: &PartDocument) -> InitialPanelValues {
    let corners = match operation(def) {
        Some(SurfacingOperation::SurfaceOffset { recipe, .. }) => recipe.corners,
        _ => None,
    };
    let Some(corners) = corners else {
        return InitialPanelValues::new();
    };
    let distances = CORNER_FIELDS.into_iter().zip(corners);
    let distances = distances.map(|(field, cm)| (field.to_owned(), expr_val(10.0 * cm, "mm")));
    let mut shown: InitialPanelValues = distances.collect();
    shown.insert("surfaces".into(), shown_surfaces(def));
    shown
}

/// Why this tool can never use the surface `item`: a trim can remove its corners.
///
/// Example: `let why = refused_pick(doc, eval, "body:3");`
pub(crate) fn refused_pick(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    item: &str,
) -> Option<String> {
    let values = InitialPanelValues::from([("surfaces".into(), sel_val(vec![item.to_owned()]))]);
    let part = eval.evaluate(doc).ok()?;
    let keys = PanelInput::new(doc, &part, &VARIABLE_OFFSET_SPEC, &values).surfaces("surfaces");
    let key = keys.ok()?.into_iter().next()?;
    let source = resolve_canonical_surface(doc, eval, 0, &key, "", KIND_SURFACE_OFFSET).ok()?;
    let source = source.geom_ref?;
    let sources = live_sources(doc, eval, [&source]).ok()?;
    let read = surface_and_trim(&sources, &source, doc.first_rolled_back());
    let is_trimmed = read.ok()?.1.is_some();
    is_trimmed.then(|| TRIMMED_SOURCE.to_owned())
}

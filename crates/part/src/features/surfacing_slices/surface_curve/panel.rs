// SPDX-License-Identifier: GPL-2.0-only
//! The panel of Curve on Surface.
use super::{
    super::panel_parts::{choice, number, quantity, shown_choice, shown_surfaces, toggle},
    MODES, curve_shape, mode_name,
};
use crate::{
    feature::surfacing_feature::surface_and_trim,
    features::{
        field::picks,
        panel_input::{PanelInput, PanelRequest, point_text},
        spec::{open_section, prelude::*},
    },
};
use oblikovati_api::wire::featureargs::KIND_CURVE_ON_SURFACE;
use serde_json::json;

const SURFACE_POINTS: &str = SelectorKind::SURFACE_POINTS;

pub(super) const SECTIONS: &[SectionBlueprint] = &[open_section(
    "curve_on_surface",
    "Curve on Surface",
    &[
        picks("surface", "Surface", SelectorKind::Face, 1, Some(1)),
        picks(SURFACE_POINTS, "Points", SelectorKind::Vertex, 2, None),
        choice("mode", "Point Type", &[MODES[0].0, MODES[1].0], MODES[0].0),
        quantity("degree", "Degree", Dimension::Unitless, "3"),
        toggle("closed", "Closed", false),
        toggle("visual", "Visual", false),
    ],
)];

pub(super) fn request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let usage = match input.toggle("visual")? {
        true => "visual",
        false => "geometry",
    };
    let args = json!({
        "surface": { "referenceKey": input.surfaces("surface")?[0] },
        "points": input.points(SURFACE_POINTS)?,
        "mode": input.choice_as("mode", &MODES)?,
        "degree": input.count("degree")?,
        "closed": input.toggle("closed")?,
        "usage": usage,
    });
    Ok(PanelRequest::feature(KIND_CURVE_ON_SURFACE, args))
}

pub(super) fn show(def: &PartFeatureDefinition, doc: &PartDocument) -> InitialPanelValues {
    let Some(shape) = curve_shape(def) else {
        return InitialPanelValues::new();
    };
    panel_map([
        ("surface", shown_surfaces(def)),
        (SURFACE_POINTS, sel_val(shown_points(def, doc))),
        ("mode", shown_choice(&MODES, mode_name(shape.mode))),
        ("degree", number(shape.degree as f64)),
        ("closed", PanelValue::Toggle(shape.closed)),
        ("visual", PanelValue::Toggle(shape.visual)),
    ])
}

/// The feature keeps parameters, and the panel shows their places on the current surface.
fn shown_points(def: &PartFeatureDefinition, doc: &PartDocument) -> Vec<String> {
    let (PartFeatureDefinition::Surfacing(made), Some(shape)) = (def, curve_shape(def)) else {
        return Vec::new();
    };
    let surface = made.input_refs().body_refs.first();
    let read = |surface| surface_and_trim(&doc.to_eval_snapshot(), surface, None).ok();
    let Some((patch, _)) = surface.and_then(read) else {
        return Vec::new();
    };
    let place = |[u, v]: &[f64; 2]| point_text(patch.eval(*u, *v));
    shape.uv_points.iter().map(place).collect()
}

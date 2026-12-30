// SPDX-License-Identifier: GPL-2.0-only
//! Freeform Face and Convert to Freeform: cages from four corners or from a surface (#4395).
//!
//! The API has no kinds for them.
mod panel;
mod wire_add;

use super::{SurfacingSliceConfig, panel_parts::operation, surfacing_slice_spec};
use crate::{
    feature::surfacing_feature::SurfacingOperation,
    features::{arg_edit::edit_with_args, spec::prelude::*},
};
pub(crate) use panel::convert_shows;
pub(crate) use wire_add::{CONVERT_ARGS, FACE_ARGS, add_converted, add_face};

pub(crate) const KIND_FACE: &str = "freeformFace";
pub(crate) const KIND_CONVERT: &str = "freeformConvert";

pub(crate) const CONVERT_COMMAND: &str = "Freeform.Convert";

const FACE_CONFIG: SurfacingSliceConfig = SurfacingSliceConfig {
    command_id: "Freeform.Face",
    label: "Freeform Face",
    tab: "Freeform",
    category: "Create",
    alias: "FFFA",
    primary_word: "FREEFORMFACE",
    aliases: &[],
    syntax: "FREEFORMFACE (four corners)",
    prompt: "Select face corners or an edge on a plane or existing vertices",
    options: &[],
    button_style: SMALL_ICON_BUTTON,
    min_picks: 4,
    sections: panel::FACE,
    primary_quantity_id: None,
    require_positive_primary: false,
    hydrate_edit: panel::show_face,
    scalars: |_, _| Vec::new(),
    apply_edit,
    panel_request: panel::face_request,
};

pub(crate) const FACE_SPEC: PartSliceSpec = surfacing_slice_spec(FACE_CONFIG);

pub(crate) const CONVERT_SPEC: PartSliceSpec = surfacing_slice_spec(SurfacingSliceConfig {
    command_id: CONVERT_COMMAND,
    label: "Convert to Freeform",
    alias: "FFCO",
    primary_word: "FREEFORMCONVERT",
    syntax: "FREEFORMCONVERT (face) [length faces] [width faces]",
    prompt: "Select a face with four sides",
    min_picks: 1,
    sections: panel::CONVERT,
    hydrate_edit: panel::show_converted,
    panel_request: panel::convert_request,
    ..FACE_CONFIG
});

/// The corners of a cage with one face.
fn face_corners(def: &PartFeatureDefinition) -> Option<&[[f64; 3]]> {
    match operation(def)? {
        SurfacingOperation::SubdSurface { vertices, .. } => Some(vertices),
        _ => None,
    }
}

/// The number of faces and the deviation in cm of each direction.
fn grid_spacing(def: &PartFeatureDefinition) -> Option<[(usize, Option<f64>); 2]> {
    let PartFeatureDefinition::Surfacing(cage) = def else {
        return None;
    };
    let (faces, deviation_cm) = cage.curve_edit_recipe()?.grid_spacing()?;
    Some([0, 1].map(|axis| (faces[axis], deviation_cm[axis])))
}

fn apply_edit(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    _: &PartFeatureDefinition,
    request: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    edit_with_args(doc, eval, request, &[])
}

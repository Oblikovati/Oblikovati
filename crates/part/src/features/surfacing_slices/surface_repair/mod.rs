// SPDX-License-Identifier: GPL-2.0-only
//! Untrim Surface and Edit Mesh: tools that change one selected surface or mesh (#4395).
//!
//! The API has no kinds for them.
mod panel;
mod wire_add;

use super::{SurfacingSliceConfig, panel_parts::operation, surfacing_slice_spec};
use crate::{
    feature::surfacing_feature::{SurfacingMeshKind, SurfacingOperation},
    features::{
        arg_edit::{ScalarArg, edit_with_args, scalar_list},
        spec::prelude::*,
    },
};
pub(crate) use wire_add::{EDIT_MESH_ARGS, UNTRIM_ARGS, add_edited_mesh, add_untrim};

pub(crate) const KIND_UNTRIM: &str = "untrim";
pub(crate) const KIND_EDIT_MESH: &str = "editMesh";

/// Panel text and API name of each mesh operation.
const MESH_TOOLS: &[(&str, &str)] = &[
    ("Convert", "convert"),
    ("Fill Holes", "fillHoles"),
    ("Smooth", "smooth"),
    ("Reduce", "reduce"),
    ("Offset", "offset"),
];

/// Panel text and API name of what an offset makes: a closed mesh, or the offset surface only.
const OFFSET_OUTPUTS: &[(&str, &str)] = &[("Solid", "solid"), ("Offset", "offset")];

/// Panel text and API name of the trims that an untrim removes.
const STAGES: &[(&str, &str)] = &[("All", "all"), ("Last", "last")];

const SCALARS: [ScalarArg; 1] = [ScalarArg {
    key: "distance",
    label: "Distance",
    unit: "cm",
}];

const UNTRIM_CONFIG: SurfacingSliceConfig = SurfacingSliceConfig {
    command_id: "Surface.Untrim",
    label: "Untrim Surface",
    tab: "Surface",
    category: "Modify",
    alias: "SUT",
    primary_word: "SURFUNTRIM",
    aliases: &[],
    syntax: "SURFUNTRIM (surface)",
    prompt: "Select a trimmed surface",
    options: &[],
    button_style: SMALL_ICON_BUTTON,
    min_picks: 1,
    sections: panel::UNTRIM,
    primary_quantity_id: None,
    require_positive_primary: false,
    hydrate_edit: panel::show_untrim,
    scalars,
    apply_edit,
    panel_request: panel::untrim_request,
};

pub(crate) const UNTRIM_SPEC: PartSliceSpec = surfacing_slice_spec(UNTRIM_CONFIG);

pub(crate) const EDIT_MESH_SPEC: PartSliceSpec = surfacing_slice_spec(SurfacingSliceConfig {
    command_id: "Surface.EditMesh",
    label: "Edit Mesh",
    alias: "SEM",
    primary_word: "SURFEDITMESH",
    syntax: "SURFEDITMESH (body) [Convert|Fill Holes|Smooth|Reduce|Offset]",
    prompt: "Select a mesh or a surface, and an operation",
    sections: panel::EDIT_MESH,
    hydrate_edit: panel::show_mesh,
    panel_request: panel::mesh_request,
    ..UNTRIM_CONFIG
});

fn scalars(def: &PartFeatureDefinition, _: &ParameterSheet) -> Vec<FeatureScalar> {
    let distance = match operation(def) {
        Some(SurfacingOperation::MeshSurface {
            kind: SurfacingMeshKind::MeshOffset,
            factor,
            ..
        }) => Some(*factor),
        _ => None,
    };
    scalar_list(&SCALARS, [distance])
}

fn apply_edit(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    _: &PartFeatureDefinition,
    request: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    edit_with_args(doc, eval, request, &SCALARS)
}

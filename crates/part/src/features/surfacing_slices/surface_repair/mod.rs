// SPDX-License-Identifier: GPL-2.0-only
//! Untrim Surface and Edit Mesh: tools that change one selected surface or mesh (#4395).
//!
//! The API has no kinds for them.
mod bridge;
mod curves;
mod cut;
#[cfg(test)]
pub(crate) use mesh_tools::tests::add_mesh;
#[cfg(test)]
mod edit_args_tests;
#[cfg(test)]
mod entity_places_tests;
mod mesh_tools;
mod panel;
mod position;
mod reduce;
mod region_fields;
mod repair;
mod report;
mod result_map;
mod smooth;
mod subset;
mod wire_add;
mod wire_inputs;

use super::{SurfacingSliceConfig, panel_parts::operation, surfacing_slice_spec};
use crate::{
    feature::surfacing_feature::{SurfacingMeshKind, SurfacingOperation},
    features::{
        arg_edit::{ScalarArg, edit_with_args, scalar_list},
        spec::prelude::*,
    },
};
pub(crate) use mesh_tools::{disabled, fit_panel, is_shown, mesh_size_field, prompt};
pub(crate) use panel::{chosen_borders, shown_borders};
pub(crate) use reduce::follow_edit;
pub(crate) use report::{is_measured_mesh, mesh_lines};
pub(crate) use result_map::{result_display, shows_display};
pub(crate) use subset::{hides_subset, is_new_subset};
pub(crate) use wire_add::{EDIT_MESH_ARGS, UNTRIM_ARGS, add_edited_mesh, add_untrim};
pub(super) use wire_inputs::listed_numbers;

pub(crate) const EDIT_MESH_COMMAND: &str = "Surface.EditMesh";
pub(crate) const KIND_UNTRIM: &str = "untrim";
pub(crate) const KIND_EDIT_MESH: &str = "editMesh";

/// Panel text and API name of what an offset makes: a closed mesh, or the offset surface only.
const OFFSET_OUTPUTS: &[(&str, &str)] = &[("Solid", "solid"), ("Offset", "offset")];

/// Panel text and API name of the shape of the triangles in a hole.
const QUALITIES: &[(&str, &str)] = &[("Faired", "faired"), ("Flat", "flat")];

/// Panel text and API name of the trims that an untrim removes.
const STAGES: &[(&str, &str)] = &[("All", "all"), ("Last", "last")];

const SCALARS: [ScalarArg; 2] = [
    ScalarArg {
        key: "distance",
        label: "Distance",
        unit: "cm",
    },
    ScalarArg {
        key: "tolerance",
        label: "Tolerance",
        unit: "cm",
    },
];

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
    command_id: EDIT_MESH_COMMAND,
    label: "Edit Mesh",
    alias: "SEM",
    primary_word: "SURFEDITMESH",
    syntax: "SURFEDITMESH (body) [Convert|Fill Holes|Smooth|Reduce|Offset|Weld Vertices|Stitch|Merge|Reverse|Repair|Patch|Cut|Subset|Delete|Bridge|Position|Intersect|Boundaries]",
    prompt: "Select a mesh or a surface, and an operation",
    sections: panel::EDIT_MESH,
    hydrate_edit: panel::show_mesh,
    panel_request: panel::mesh_request,
    ..UNTRIM_CONFIG
});

fn scalars(def: &PartFeatureDefinition, _: &ParameterSheet) -> Vec<FeatureScalar> {
    use SurfacingMeshKind as K;
    let Some(SurfacingOperation::MeshSurface { kind, factor, .. }) = operation(def) else {
        return Vec::new();
    };
    let distance = (*kind == K::MeshOffset).then_some(*factor);
    let tolerance = matches!(kind, K::MeshWeld | K::MeshStitch).then_some(*factor);
    scalar_list(&SCALARS, [distance, tolerance])
}

fn apply_edit(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    _: &PartFeatureDefinition,
    request: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    edit_with_args(doc, eval, request, &SCALARS)
}

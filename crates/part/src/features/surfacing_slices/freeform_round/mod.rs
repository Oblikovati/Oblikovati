// SPDX-License-Identifier: GPL-2.0-only
//! Freeform Cylinder, Sphere, and Torus: the round cages of the freeform tools (#4395).
//!
//! The API has no kinds for them, so the kinds and the argument names are of this host.
mod panel;
mod wire_add;

use super::{SurfacingSliceConfig, edits_ext::freeform_scalars, surfacing_slice_spec};
use crate::features::{
    arg_edit::{ScalarArg, edit_with_args},
    spec::prelude::*,
};
pub(crate) use wire_add::{
    CYLINDER_ARGS, SPHERE_ARGS, TORUS_ARGS, add_cylinder, add_sphere, add_torus,
};

pub(crate) const KIND_CYLINDER: &str = "freeformCylinder";
pub(crate) const KIND_SPHERE: &str = "freeformSphere";
pub(crate) const KIND_TORUS: &str = "freeformTorus";

const RADIUS: &[ScalarArg] = &[ScalarArg {
    key: "radius",
    label: "Radius",
    unit: "cm",
}];

pub(crate) const CYLINDER_SPEC: PartSliceSpec = surfacing_slice_spec(SurfacingSliceConfig {
    command_id: "Freeform.Cylinder",
    label: "Freeform Cylinder",
    alias: "FFCY",
    primary_word: "FREEFORMCYLINDER",
    syntax: "FREEFORMCYLINDER [radius] [height]",
    prompt: "Specify the radius and the height of the Freeform Cylinder",
    sections: panel::CYLINDER,
    hydrate_edit: panel::show_cylinder,
    panel_request: panel::cylinder_request,
    ..ROUND
});

pub(crate) const SPHERE_SPEC: PartSliceSpec = surfacing_slice_spec(SurfacingSliceConfig {
    command_id: "Freeform.Sphere",
    label: "Freeform Sphere",
    alias: "FFSP",
    primary_word: "FREEFORMSPHERE",
    syntax: "FREEFORMSPHERE [radius]",
    prompt: "Specify the radius of the Freeform Sphere",
    sections: panel::SPHERE,
    hydrate_edit: panel::show_sphere,
    panel_request: panel::sphere_request,
    ..ROUND
});

pub(crate) const TORUS_SPEC: PartSliceSpec = surfacing_slice_spec(SurfacingSliceConfig {
    command_id: "Freeform.Torus",
    label: "Freeform Torus",
    alias: "FFTO",
    primary_word: "FREEFORMTORUS",
    syntax: "FREEFORMTORUS [radius] [ring]",
    prompt: "Specify the radius and the ring radius of the Freeform Torus",
    sections: panel::TORUS,
    hydrate_edit: panel::show_torus,
    panel_request: panel::torus_request,
    ..ROUND
});

/// What the three slices have in common.
const ROUND: SurfacingSliceConfig = SurfacingSliceConfig {
    command_id: "",
    label: "",
    tab: "Freeform",
    category: "Create",
    alias: "",
    primary_word: "",
    aliases: &[],
    syntax: "",
    prompt: "",
    options: &[],
    button_style: LARGE_ICON_BUTTON,
    min_picks: 0,
    sections: &[],
    primary_quantity_id: Some("radius"),
    require_positive_primary: true,
    hydrate_edit: |_, _| InitialPanelValues::new(),
    scalars: freeform_scalars,
    apply_edit,
    panel_request: panel::sphere_request,
};

fn apply_edit(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    _def: &PartFeatureDefinition,
    request: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    edit_with_args(doc, eval, request, RADIUS)
}

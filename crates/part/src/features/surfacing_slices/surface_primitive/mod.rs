// SPDX-License-Identifier: GPL-2.0-only
//! Surface Primitive: a plane, cube, cylinder, sphere, cone, or torus of NURBS surfaces (#4395).
//!
//! The API has no kind for it; the name is that of the previous host.
mod panel;
pub(crate) use panel::is_shown;
mod shown;
mod wire_add;

use super::{SurfacingSliceConfig, surfacing_slice_spec};
use crate::features::{
    arg_edit::{ScalarArg, edit_with_args, scalar_list},
    spec::prelude::*,
};
use shown::shown_primitive;
pub(crate) use wire_add::{PRIMITIVE_ARGS, add_primitive};

pub(crate) const KIND_PRIMITIVE: &str = "surfacePrimitive";
/// The option to keep the sizes, so that Edit Feature and the parameters can change them.
const HISTORY: &str = "history";

/// One shape: panel text, API name, and the arguments that it reads.
struct PrimitiveShape {
    label: &'static str,
    name: &'static str,
    args: &'static [&'static str],
}

const fn shape(
    label: &'static str,
    name: &'static str,
    args: &'static [&'static str],
) -> PrimitiveShape {
    PrimitiveShape { label, name, args }
}

const SHAPES: [PrimitiveShape; 6] = [
    shape("Plane", "plane", &["axis", "width", "depth"]),
    shape("Cube", "cube", &["width", "depth", "height"]),
    shape(
        "Cylinder",
        "cylinder",
        &["axis", "radius", "height", "sweep", "capped"],
    ),
    shape("Sphere", "sphere", &["sphereType", "radius", "sweep"]),
    shape(
        "Cone",
        "cone",
        &[
            "axis",
            "radius",
            "secondRadius",
            "height",
            "sweep",
            "capped",
        ],
    ),
    shape(
        "Torus",
        "torus",
        &["axis", "majorRadius", "minorRadius", "sweep"],
    ),
];

/// The sphere types: panel text and API name. The first one is the default.
const SPHERE_TYPES: [(&str, &str); 2] = [("Surface", "surface"), ("Shell No-Pole", NO_POLES)];
/// Six patches without a degenerate point.
const NO_POLES: &str = "shellNoPole";

const fn length(key: &'static str, label: &'static str) -> ScalarArg {
    let unit = "cm";
    ScalarArg { key, label, unit }
}

const SCALARS: [ScalarArg; 8] = [
    length("radius", "Radius"),
    length("secondRadius", "Second Radius"),
    length("width", "Width"),
    length("depth", "Depth"),
    length("height", "Height"),
    length("majorRadius", "Major Radius"),
    length("minorRadius", "Minor Radius"),
    ScalarArg {
        key: "sweep",
        label: "Sweep",
        unit: "deg",
    },
];

pub(crate) const PRIMITIVE_SPEC: PartSliceSpec = PartSliceSpec {
    // The user moves a new primitive, or changes its control points, next.
    selects_result: true,
    ..surfacing_slice_spec(PRIMITIVE_CONFIG)
};

const PRIMITIVE_CONFIG: SurfacingSliceConfig = SurfacingSliceConfig {
    command_id: "Surface.Primitive",
    label: "Surface Primitive",
    tab: "Surface",
    category: "Create",
    alias: "SPR",
    primary_word: "SURFPRIMITIVE",
    aliases: &[],
    syntax: "SURFPRIMITIVE [Plane|Cube|Cylinder|Sphere|Cone|Torus]",
    prompt: "Select a shape and give its sizes",
    options: &[],
    button_style: SMALL_ICON_BUTTON,
    min_picks: 0,
    sections: panel::SECTIONS,
    primary_quantity_id: None,
    require_positive_primary: false,
    hydrate_edit: panel::show,
    scalars,
    apply_edit,
    panel_request: panel::request,
};

fn scalars(def: &PartFeatureDefinition, _: &ParameterSheet) -> Vec<FeatureScalar> {
    let sizes = shown_primitive(def).map_or([None; 8], |shown| shown.sizes);
    scalar_list(&SCALARS, sizes)
}

fn apply_edit(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    _: &PartFeatureDefinition,
    request: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    edit_with_args(doc, eval, request, &SCALARS)
}

#[cfg(test)]
mod tests;

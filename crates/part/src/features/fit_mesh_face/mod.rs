// SPDX-License-Identifier: GPL-2.0-only
//! Vertical `FeatureSlice` for `Part.FitMeshFace`: a plane, cylinder, cone, or sphere through the
//! selected facets of a mesh (#4395).
mod panel;
mod wire_add;

use crate::{
    feature::fit_mesh_face::FitMeshFaceType,
    features::{
        arg_edit::{ScalarArg, edit_with_args, scalar_list},
        panel_values::face_values,
        spec::prelude::*,
    },
};
pub(crate) use wire_add::{ARGS, wire_add};

/// The contract has no name for this kind.
pub(crate) const KIND_FIT_MESH_FACE: &str = "fitMeshFace";

/// Panel text and API name of each surface type that the kernel can solve.
const FACE_TYPES: &[(&str, &str)] = &[
    ("Automatic", "automatic"),
    ("Plane", "plane"),
    ("Cylinder", "cylinder"),
    ("Cone", "cone"),
    ("Sphere", "sphere"),
];

const SCALARS: [ScalarArg; 1] = [ScalarArg {
    key: "tolerance",
    label: "Tolerance",
    unit: "cm",
}];

pub(crate) const SPEC: PartSliceSpec = modify_slice_spec(ModifySliceConfig {
    command_id: "Part.FitMeshFace",
    label: "Fit Mesh Face",
    alias: "FMF",
    primary_word: "FITMESHFACE",
    aliases: &[],
    syntax: "FITMESHFACE (mesh facets)... <tolerance>",
    prompt: "Select facets of a mesh",
    options: &[],
    button_style: LARGE_ICON_BUTTON,
    sections: panel::SECTIONS,
    primary_quantity_id: Some("tolerance"),
    require_positive_primary: true,
    hydrate_edit,
    scalars,
    apply_edit,
    panel_request: panel::panel_request,
});

fn hydrate_edit(def: &PartFeatureDefinition, _: &PartDocument) -> InitialPanelValues {
    let PartFeatureDefinition::FitMeshFace(fit) = def else {
        return InitialPanelValues::new();
    };
    panel_map([
        ("facets", face_values(fit.facets())),
        ("face_type", choice_value(fit.face_type().label())),
        ("brush_size", expr_val(f64::from(fit.brush_size()), "")),
        ("tolerance", expr_val(fit.tolerance_cm(), "cm")),
    ])
}

fn scalars(def: &PartFeatureDefinition, _: &ParameterSheet) -> Vec<FeatureScalar> {
    let PartFeatureDefinition::FitMeshFace(fit) = def else {
        return Vec::new();
    };
    scalar_list(&SCALARS, [Some(fit.tolerance_cm())])
}

fn face_type(name: &str) -> Option<FitMeshFaceType> {
    let (label, _) = FACE_TYPES.iter().find(|(_, api)| *api == name)?;
    let mut all = FitMeshFaceType::ALL.into_iter();
    all.find(|kind| kind.label() == *label)
}

fn apply_edit(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    _: &PartFeatureDefinition,
    request: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    edit_with_args(doc, eval, request, &SCALARS)
}

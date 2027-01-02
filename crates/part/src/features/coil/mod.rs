// SPDX-License-Identifier: GPL-2.0-only
//! Vertical `FeatureSlice` for `Create.Coil`: a profile that moves along a helix or a flat spiral.
mod panel;
mod wire_add;

use crate::{
    feature::{
        sketch_coil::{CoilAxisSource, CoilHandedness, CoilMethod, SketchCoilDefinition},
        work_axis::WorkAxisReference,
    },
    features::{
        arg_edit::{ScalarArg, edit_with_args, scalar_list},
        spec::{FEATURE_WIRE, PartSliceMeta, prelude::*},
    },
};
pub(crate) use panel::panel_request;
pub(crate) use wire_add::wire_add;

const SCALARS: [ScalarArg; 4] = [
    ScalarArg {
        key: "pitch",
        label: "Pitch",
        unit: "cm",
    },
    ScalarArg {
        key: "revolutions",
        label: "Revolutions",
        unit: "ul",
    },
    ScalarArg {
        key: "height",
        label: "Height",
        unit: "cm",
    },
    ScalarArg {
        key: "taper",
        label: "Taper",
        unit: "deg",
    },
];

const META: PartSliceMeta = PartSliceMeta {
    command_id: "Create.Coil",
    label: "Coil",
    tab: "3D Model",
    category: "Create",
    alias: "COIL",
    primary_word: "HELIX",
    aliases: &[],
    syntax: "HELIX (profile) (axis) [pitch]",
    prompt: "Select closed profile and coil axis",
    options: &[
        "PitchAndRevolution",
        "RevolutionAndHeight",
        "PitchAndHeight",
        "Spiral",
    ],
    default_chord: None,
    button_style: LARGE_ICON_BUTTON,
    min_picks: 2,
    supports_dim_input: true,
    wire_endpoints: FEATURE_WIRE,
};

pub(crate) const SPEC: PartSliceSpec = PartSliceSpec {
    meta: META,
    sections: panel::SECTIONS,
    primary_quantity_id: Some("pitch"),
    require_positive_primary: true,
    hydrate_edit,
    scalars,
    apply_edit,
    panel_request,
    selects_result: false,
};

fn hydrate_edit(def: &PartFeatureDefinition, doc: &PartDocument) -> InitialPanelValues {
    let PartFeatureDefinition::SketchCoil(coil) = def else {
        return InitialPanelValues::new();
    };
    let mut values = shape_values(coil, doc);
    values.extend(size_values(coil, doc));
    values.extend(panel::end_values(&panel::START, coil.start_end(), doc));
    values.extend(panel::end_values(&panel::END, coil.end_end(), doc));
    values
}

fn shape_values(coil: &SketchCoilDefinition, doc: &PartDocument) -> InitialPanelValues {
    let profile = profile_tag(doc, coil.sketch(), coil.selection());
    let rotation = match coil.handedness() {
        CoilHandedness::Left => "Left",
        CoilHandedness::Right => "Right",
    };
    let operation = coil.boolean_target().map(|(operation, _, _)| operation);
    panel_map([
        ("profile", sel_val(profile.into_iter().collect())),
        ("axis", sel_val(vec![axis_tag(coil)])),
        ("flip_axis", PanelValue::Toggle(coil.axis_reversed())),
        ("rotation", choice_value(rotation)),
        ("taper", angle_value(&coil.taper(), doc)),
        ("boolean", boolean_value(operation)),
    ])
}

fn axis_tag(coil: &SketchCoilDefinition) -> String {
    match coil.axis() {
        CoilAxisSource::SketchLine(line) => format!("sketch:{}/entity/{}", coil.sketch().0, line.0),
        CoilAxisSource::WorkAxis(WorkAxisReference::OriginX) => "origin/axis/x".into(),
        CoilAxisSource::WorkAxis(WorkAxisReference::OriginY) => "origin/axis/y".into(),
        CoilAxisSource::WorkAxis(WorkAxisReference::OriginZ) => "origin/axis/z".into(),
        CoilAxisSource::WorkAxis(WorkAxisReference::Feature(id)) => format!("axis/{}", id.0),
    }
}

/// The method, and only the sizes that this method uses.
fn size_values(coil: &SketchCoilDefinition, doc: &PartDocument) -> InitialPanelValues {
    let method = match coil.method() {
        CoilMethod::PitchAndRevolution => "PitchAndRevolution",
        CoilMethod::RevolutionAndHeight => "RevolutionAndHeight",
        CoilMethod::PitchAndHeight => "PitchAndHeight",
        CoilMethod::Spiral => "Spiral",
    };
    let mut values = panel_map([("method", choice_value(method))]);
    let lengths = [("pitch", coil.pitch()), ("height", coil.height())];
    for (id, length) in lengths {
        values.extend(length.map(|length| (id.to_owned(), length_value(&length, doc))));
    }
    let turns = coil.revolutions().map(|turns| expr_val(turns, ""));
    values.extend(turns.map(|turns| ("revolutions".to_owned(), turns)));
    values
}

fn scalars(def: &PartFeatureDefinition, params: &ParameterSheet) -> Vec<FeatureScalar> {
    let PartFeatureDefinition::SketchCoil(coil) = def else {
        return Vec::new();
    };
    let taper = coil.taper().resolve(params).ok().map(f64::to_degrees);
    let taper = taper.filter(|_| coil.method() != CoilMethod::Spiral);
    let pitch = coil.pitch().and_then(|pitch| pitch.resolve(params).ok());
    let height = coil.height().and_then(|height| height.resolve(params).ok());
    scalar_list(&SCALARS, [pitch, coil.revolutions(), height, taper])
}

fn apply_edit(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    _def: &PartFeatureDefinition,
    request: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    edit_with_args(doc, eval, request, &SCALARS)
}

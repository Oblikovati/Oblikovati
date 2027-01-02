// SPDX-License-Identifier: GPL-2.0-only
//! Vertical `FeatureSlice` for `Modify.BendPart`: bend a solid body about a sketch line (#4424).
mod panel;
mod wire_add;

use crate::{
    feature::bend_part::{BendDirection, BendMethod},
    features::{
        arg_edit::{ScalarArg, edit_with_args, scalar_list},
        spec::prelude::*,
    },
};
pub(crate) use wire_add::{ARGS, wire_add};

const SCALARS: [ScalarArg; 3] = [
    ScalarArg {
        key: "radius",
        label: "Bend Radius",
        unit: "cm",
    },
    ScalarArg {
        key: "angle",
        label: "Bend Angle",
        unit: "deg",
    },
    ScalarArg {
        key: "arcLength",
        label: "Arc Length",
        unit: "cm",
    },
];

pub(crate) const SPEC: PartSliceSpec = modify_slice_spec(ModifySliceConfig {
    command_id: "Modify.BendPart",
    label: "Bend Part",
    alias: "BND",
    primary_word: "BENDPART",
    aliases: &[],
    syntax: "BENDPART (sketch line) <radius> <angle>",
    prompt: "Select sketch bend line on solid body",
    options: &[],
    button_style: LARGE_ICON_BUTTON,
    sections: panel::SECTIONS,
    primary_quantity_id: Some("radius"),
    require_positive_primary: true,
    hydrate_edit,
    scalars,
    apply_edit,
    panel_request: panel::panel_request,
});

fn hydrate_edit(def: &PartFeatureDefinition, _: &PartDocument) -> InitialPanelValues {
    let PartFeatureDefinition::BendPart(bend) = def else {
        return InitialPanelValues::new();
    };
    let line = format!("sketch:{}/entity/{}", bend.sketch().0, bend.line_entity().0);
    let flip = bend.direction() == BendDirection::Down;
    panel_map([
        ("line", sel_val(vec![line])),
        ("body", body_values([bend.body()])),
        ("method", choice_value(BendMethod::label(bend.method()))),
        ("radius", expr_val(bend.radius_cm(), "cm")),
        ("angle", expr_val(bend.angle_rad().to_degrees(), "deg")),
        ("arc_length", expr_val(bend.arc_length_cm(), "cm")),
        ("flip", PanelValue::Toggle(flip)),
        ("bend_minimum", PanelValue::Toggle(true)),
    ])
}

/// The two numbers that the method uses; the third one follows from them.
fn scalars(def: &PartFeatureDefinition, _: &ParameterSheet) -> Vec<FeatureScalar> {
    let PartFeatureDefinition::BendPart(bend) = def else {
        return Vec::new();
    };
    let radius = Some(bend.radius_cm());
    let angle = Some(bend.angle_rad().to_degrees());
    let arc = Some(bend.arc_length_cm());
    let used = match bend.method() {
        BendMethod::RadiusAndAngle => [radius, angle, None],
        BendMethod::RadiusAndArcLength => [radius, None, arc],
        BendMethod::ArcLengthAndAngle => [None, angle, arc],
    };
    scalar_list(&SCALARS, used)
}

fn apply_edit(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    _def: &PartFeatureDefinition,
    request: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    edit_with_args(doc, eval, request, &SCALARS)
}

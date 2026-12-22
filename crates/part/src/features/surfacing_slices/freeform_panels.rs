// SPDX-License-Identifier: GPL-2.0-only
//! The panels of the freeform box, plane, and ball as API arguments (#4308).
use crate::feature::freeform::FreeformPrimitive;
use crate::features::{
    PartFeatureKind,
    panel_input::{PanelInput, PanelRequest, PanelRequestFn},
    spec::prelude::*,
};
use oblikovati_api::wire::featureargs::{
    KIND_FREEFORM_BOX, KIND_FREEFORM_PLANE, KIND_FREEFORM_QUAD_BALL,
};
use serde_json::{Value, json};

/// The number of cage faces along each side.
pub(super) const LEVEL_OPTS: &[&str] = &["Level1", "Level2", "Level3", "Level4"];

const LEVEL: FieldBlueprint = FieldBlueprint::Choice {
    id: "level",
    label: "Subdivision",
    options: LEVEL_OPTS,
    default_selected: "Level2",
    radio: false,
};

const fn size(id: &'static str, label: &'static str, default_expr: &'static str) -> FieldBlueprint {
    FieldBlueprint::Quantity {
        id,
        label,
        dimension: Dimension::Length,
        default_expr,
    }
}

pub(super) const BOX_SECTIONS: &[SectionBlueprint] = &[SectionBlueprint {
    id: "freeform_box",
    title: "Freeform Box",
    collapsed: false,
    fields: &[
        size("sizeX", "Length", "5.0 cm"),
        size("sizeY", "Width", "5.0 cm"),
        size("sizeZ", "Height", "5.0 cm"),
        LEVEL,
    ],
}];

pub(super) const PLANE_SECTIONS: &[SectionBlueprint] = &[SectionBlueprint {
    id: "freeform_plane",
    title: "Freeform Plane",
    collapsed: false,
    fields: &[
        size("sizeX", "Length", "7.5 cm"),
        size("sizeY", "Width", "7.5 cm"),
        LEVEL,
    ],
}];

pub(super) const BALL_SECTIONS: &[SectionBlueprint] = &[SectionBlueprint {
    id: "freeform_quadball",
    title: "Freeform QuadBall",
    collapsed: false,
    fields: &[size("radius", "Radius", "5.0 cm"), LEVEL],
}];

pub(super) fn panel_request(kind: PartFeatureKind) -> Option<PanelRequestFn> {
    Some(match kind {
        PartFeatureKind::FreeformBox => box_request,
        PartFeatureKind::FreeformPlane => plane_request,
        PartFeatureKind::FreeformQuadBall => ball_request,
        _ => return None,
    })
}

fn level(input: &mut PanelInput<'_>) -> Result<Value, DomainError> {
    let choice = input.choice("level")?;
    let position = LEVEL_OPTS.iter().position(|option| *option == choice);
    let position = position.ok_or_else(|| input.refuse("level", LEVEL_OPTS.join(", ")))?;
    Ok(json!(position + 1))
}

fn box_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let args = json!({
        "sizeX": input.expression("sizeX")?,
        "sizeY": input.expression("sizeY")?,
        "sizeZ": input.expression("sizeZ")?,
        "level": level(input)?,
    });
    Ok(PanelRequest::feature(KIND_FREEFORM_BOX, args))
}

fn plane_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let args = json!({
        "sizeX": input.expression("sizeX")?,
        "sizeY": input.expression("sizeY")?,
        "level": level(input)?,
    });
    Ok(PanelRequest::feature(KIND_FREEFORM_PLANE, args))
}

fn ball_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let args = json!({ "radius": input.expression("radius")?, "level": level(input)? });
    Ok(PanelRequest::feature(KIND_FREEFORM_QUAD_BALL, args))
}

/// A freeform body that another tool made can have more than one primitive.
fn only_primitive(def: &PartFeatureDefinition) -> Option<&FreeformPrimitive> {
    match def {
        PartFeatureDefinition::Freeform(body) => match body.primitives() {
            [only] => Some(only),
            _ => None,
        },
        _ => None,
    }
}

pub(super) fn hydrate_box(def: &PartFeatureDefinition, _: &PartDocument) -> InitialPanelValues {
    let Some(FreeformPrimitive::Box(shown)) = only_primitive(def) else {
        return InitialPanelValues::new();
    };
    panel_map([
        ("sizeX", expr_val(shown.length_cm, "cm")),
        ("sizeY", expr_val(shown.width_cm, "cm")),
        ("sizeZ", expr_val(shown.height_cm, "cm")),
        (
            "level",
            choice_value(&format!("Level{}", shown.length_faces)),
        ),
    ])
}

pub(super) fn hydrate_plane(def: &PartFeatureDefinition, _: &PartDocument) -> InitialPanelValues {
    let Some(FreeformPrimitive::Plane(shown)) = only_primitive(def) else {
        return InitialPanelValues::new();
    };
    panel_map([
        ("sizeX", expr_val(shown.length_cm, "cm")),
        ("sizeY", expr_val(shown.width_cm, "cm")),
        (
            "level",
            choice_value(&format!("Level{}", shown.length_faces)),
        ),
    ])
}

pub(super) fn hydrate_ball(def: &PartFeatureDefinition, _: &PartDocument) -> InitialPanelValues {
    let Some(FreeformPrimitive::Quadball(shown)) = only_primitive(def) else {
        return InitialPanelValues::new();
    };
    panel_map([
        ("radius", expr_val(shown.radius_cm, "cm")),
        ("level", choice_value(&format!("Level{}", shown.faces))),
    ])
}

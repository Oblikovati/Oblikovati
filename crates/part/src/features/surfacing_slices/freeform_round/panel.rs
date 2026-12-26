// SPDX-License-Identifier: GPL-2.0-only
//! The panels of the round freeform cages, and their `features.add` requests.
use super::{
    super::{freeform_panels::only_primitive, panel_parts::number},
    KIND_CYLINDER, KIND_SPHERE, KIND_TORUS,
};
use crate::{
    feature::{
        freeform::{FreeformCylinderDirection, FreeformPrimitive},
        work_plane::WorkPlaneReference,
    },
    features::{
        field::{choice, picks, quantity, toggle},
        panel_input::{PanelInput, PanelRequest},
        spec::{open_section, prelude::*},
        wire_helpers::dto::format_plane_ref,
    },
};
use serde_json::{Value, json};

const PLANE: FieldBlueprint = picks("plane", "Plane", SelectorKind::WorkPlane, 0, Some(1));

const fn length(id: &'static str, label: &'static str, default: &'static str) -> FieldBlueprint {
    quantity(id, label, Dimension::Length, default)
}

const fn faces(id: &'static str, label: &'static str, default: &'static str) -> FieldBlueprint {
    quantity(id, label, Dimension::Unitless, default)
}

const DIRECTIONS: &[&str] = &["Symmetric", "One Side"];

pub(super) const CYLINDER: &[SectionBlueprint] = &[open_section(
    "freeform_cylinder",
    "Freeform Cylinder",
    &[
        PLANE,
        length("radius", "Radius", "5 cm"),
        length("height", "Height", "5 cm"),
        choice("direction", "Direction", DIRECTIONS, "Symmetric"),
        faces("around", "Faces Around", "4"),
        faces("along", "Faces along Height", "2"),
        toggle("capped", "Cap Ends", true),
    ],
)];

pub(super) const SPHERE: &[SectionBlueprint] = &[open_section(
    "freeform_sphere",
    "Freeform Sphere",
    &[
        PLANE,
        length("radius", "Radius", "5 cm"),
        faces("around", "Longitude Faces", "4"),
        faces("along", "Latitude Faces", "4"),
    ],
)];

pub(super) const TORUS: &[SectionBlueprint] = &[open_section(
    "freeform_torus",
    "Freeform Torus",
    &[
        PLANE,
        length("radius", "Radius", "5 cm"),
        length("ring", "Ring Radius", "1.2 cm"),
        faces("around", "Faces around Axis", "8"),
        faces("along", "Faces around Ring", "4"),
    ],
)];

/// The arguments that all round cages have.
fn round_args(input: &mut PanelInput<'_>) -> Result<Value, DomainError> {
    let plane = input.plane_links("plane")?.pop();
    Ok(json!({
        "plane": plane,
        "radius": input.expression("radius")?,
        "facesAround": input.count("around")?,
        "facesAlong": input.count("along")?,
    }))
}

pub(super) fn cylinder_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let mut args = round_args(input)?;
    args["height"] = json!(input.expression("height")?);
    args["capped"] = json!(input.toggle("capped")?);
    args["symmetric"] = json!(input.choice("direction")? == DIRECTIONS[0]);
    Ok(PanelRequest::feature(KIND_CYLINDER, args))
}

pub(super) fn sphere_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    Ok(PanelRequest::feature(KIND_SPHERE, round_args(input)?))
}

pub(super) fn torus_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let mut args = round_args(input)?;
    args["ring"] = json!(input.expression("ring")?);
    Ok(PanelRequest::feature(KIND_TORUS, args))
}

fn shown_round(plane: &WorkPlaneReference, radius: f64, faces: [u32; 2]) -> InitialPanelValues {
    panel_map([
        ("plane", sel_val(vec![format_plane_ref(plane)])),
        ("radius", expr_val(radius, "cm")),
        ("around", number(f64::from(faces[0]))),
        ("along", number(f64::from(faces[1]))),
    ])
}

pub(super) fn show_cylinder(def: &PartFeatureDefinition, _: &PartDocument) -> InitialPanelValues {
    let Some(FreeformPrimitive::Cylinder(shown)) = only_primitive(def) else {
        return InitialPanelValues::new();
    };
    let faces = [shown.diameter_faces, shown.height_faces];
    let mut values = shown_round(&shown.plane, shown.radius_cm, faces);
    let direction = match shown.direction {
        FreeformCylinderDirection::Symmetric => DIRECTIONS[0],
        FreeformCylinderDirection::OneSide => DIRECTIONS[1],
    };
    values.extend(panel_map([
        ("height", expr_val(shown.height_cm, "cm")),
        ("direction", choice_value(direction)),
        ("capped", PanelValue::Toggle(shown.capped)),
    ]));
    values
}

pub(super) fn show_sphere(def: &PartFeatureDefinition, _: &PartDocument) -> InitialPanelValues {
    let Some(FreeformPrimitive::Sphere(shown)) = only_primitive(def) else {
        return InitialPanelValues::new();
    };
    let faces = [shown.longitude, shown.latitude];
    shown_round(&shown.plane, shown.radius_cm, faces)
}

pub(super) fn show_torus(def: &PartFeatureDefinition, _: &PartDocument) -> InitialPanelValues {
    let Some(FreeformPrimitive::Torus(shown)) = only_primitive(def) else {
        return InitialPanelValues::new();
    };
    let faces = [shown.radius_faces, shown.ring_faces];
    let mut values = shown_round(&shown.plane, shown.radius_cm, faces);
    values.extend(panel_map([("ring", expr_val(shown.ring_cm, "cm"))]));
    values
}

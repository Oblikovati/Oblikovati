// SPDX-License-Identifier: GPL-2.0-only
//! The panels of the control-vertex sculpt and the surface deform as API arguments (#4308).
use super::panel_parts::{
    choice, number, operation, quantity, shown_choice, shown_surfaces, surfaces,
};
use crate::{
    feature::surfacing_feature::{SurfacingDeformKind, SurfacingOperation},
    features::{
        PartFeatureKind,
        panel_input::{PanelInput, PanelRequest, PanelRequestFn, point_text},
        spec::prelude::*,
    },
};
use oblikovati_api::wire::featureargs::{KIND_CV_SCULPT, KIND_DEFORM};
use serde_json::json;

const MODES: &[(&str, &str)] = &[
    ("Bend", "bend"),
    ("Twist", "twist"),
    ("Taper", "taper"),
    ("Stretch", "stretch"),
    ("Lattice", "lattice"),
];
pub(super) const MODE_OPTS: &[&str] = &["Bend", "Twist", "Taper", "Stretch", "Lattice"];
const AXES: &[&str] = &["X", "Y", "Z"];
const DIRECTIONS: [[f64; 3]; 3] = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

pub(super) const SCULPT_SECTIONS: &[SectionBlueprint] = &[SectionBlueprint {
    id: "cv_sculpt",
    title: "CV Sculpt",
    collapsed: false,
    fields: &[
        surfaces("Target Surface", 1, 1),
        quantity("u", "Control Vertex U", Dimension::Unitless, "1"),
        quantity("v", "Control Vertex V", Dimension::Unitless, "1"),
        quantity("deltaU", "Along U", Dimension::Length, "0 cm"),
        quantity("deltaV", "Along V", Dimension::Length, "0 cm"),
        quantity("deltaN", "Along Normal", Dimension::Length, "0.5 cm"),
    ],
}];

pub(super) const DEFORM_SECTIONS: &[SectionBlueprint] = &[SectionBlueprint {
    id: "deform",
    title: "Surface Deform",
    collapsed: false,
    fields: &[
        surfaces("Target Surface", 1, 1),
        choice("mode", "Mode", MODE_OPTS, "Bend"),
        quantity("magnitude", "Magnitude", Dimension::Unitless, "15.0"),
        choice("axis", "Axis", AXES, "X"),
        FieldBlueprint::Selector {
            id: "axisOrigin",
            label: "Point on Axis",
            kind: SelectorKind::Vertex,
            min_count: 0,
            max_count: Some(1),
        },
        quantity("rangeMin", "Range Start", Dimension::Unitless, "0.0"),
        quantity("rangeMax", "Range End", Dimension::Unitless, "1.0"),
        quantity("latticeU", "Lattice U", Dimension::Unitless, "3"),
        quantity("latticeV", "Lattice V", Dimension::Unitless, "3"),
        quantity("latticeW", "Lattice W", Dimension::Unitless, "2"),
    ],
}];

pub(super) fn panel_request(kind: PartFeatureKind) -> Option<PanelRequestFn> {
    Some(match kind {
        PartFeatureKind::CvSculpt => sculpt_request,
        PartFeatureKind::Deform => deform_request,
        _ => return None,
    })
}

fn target(input: &mut PanelInput<'_>) -> Result<String, DomainError> {
    match <[String; 1]>::try_from(input.surfaces("surfaces")?) {
        Ok([only]) => Ok(only),
        Err(_) => Err(input.refuse("surfaces", "one surface")),
    }
}

/// The number of a control vertex. The first one is 0.
fn vertex(input: &mut PanelInput<'_>, id: &'static str) -> Result<i64, DomainError> {
    let value = input.number(id)?;
    match value >= 0.0 && value.fract() == 0.0 && value < f64::from(u32::MAX) {
        true => Ok(value as i64),
        false => Err(input.refuse(id, "a whole number, 0 or more")),
    }
}

fn sculpt_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let moved = json!({
        "u": vertex(input, "u")?,
        "v": vertex(input, "v")?,
        "delta": [0.0, 0.0, 0.0],
        "deltaExpr": [
            input.expression("deltaU")?,
            input.expression("deltaV")?,
            input.expression("deltaN")?,
        ],
    });
    let args = json!({ "targetFaceKey": target(input)?, "deltas": [moved] });
    Ok(PanelRequest::feature(KIND_CV_SCULPT, args))
}

fn deform_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let mode = input.choice_as("mode", MODES)?;
    let axis = input.choice("axis")?;
    let axis = AXES.iter().position(|name| *name == axis);
    let axis = axis.ok_or_else(|| input.refuse("axis", "X, Y, or Z"))?;
    let mut args = json!({
        "targetBodyKey": target(input)?,
        "mode": mode,
        "axis": DIRECTIONS[axis],
        "axisOrigin": input.points("axisOrigin")?.first(),
        "magnitude": input.expression("magnitude")?,
        "rangeMin": input.expression("rangeMin")?,
        "rangeMax": input.expression("rangeMax")?,
        "latticeCounts": [0, 0, 0],
    });
    match mode {
        "lattice" => {
            let counts = [
                input.count("latticeU")?,
                input.count("latticeV")?,
                input.count("latticeW")?,
            ];
            args["latticeCounts"] = json!(counts);
        }
        _ => input.not_applicable(&["latticeU", "latticeV", "latticeW"]),
    }
    Ok(PanelRequest::feature(KIND_DEFORM, args))
}

/// A sculpt that moves several vertices shows nothing, and the edit then refuses it.
pub(super) fn hydrate_sculpt(def: &PartFeatureDefinition, _: &PartDocument) -> InitialPanelValues {
    let Some(SurfacingOperation::CvSculpt { offsets, .. }) = operation(def) else {
        return InitialPanelValues::new();
    };
    let [moved] = offsets.as_slice() else {
        return InitialPanelValues::new();
    };
    panel_map([
        ("surfaces", shown_surfaces(def)),
        ("u", number(moved.u_index as f64)),
        ("v", number(moved.v_index as f64)),
        ("deltaU", expr_val(moved.delta_uvn[0], "cm")),
        ("deltaV", expr_val(moved.delta_uvn[1], "cm")),
        ("deltaN", expr_val(moved.delta_uvn[2], "cm")),
    ])
}

pub(super) fn hydrate_deform(def: &PartFeatureDefinition, _: &PartDocument) -> InitialPanelValues {
    let Some(SurfacingOperation::DeformSurface {
        kind,
        magnitude,
        axis,
        axis_origin,
        range_min,
        range_max,
        lattice_counts,
        ..
    }) = operation(def)
    else {
        return InitialPanelValues::new();
    };
    let mode = match kind {
        SurfacingDeformKind::Bend => "bend",
        SurfacingDeformKind::Twist => "twist",
        SurfacingDeformKind::Taper => "taper",
        SurfacingDeformKind::Stretch => "stretch",
        SurfacingDeformKind::LatticeFfd => "lattice",
    };
    let axis = AXES.get(usize::from(*axis)).copied().unwrap_or_default();
    let mut shown = panel_map([
        ("surfaces", shown_surfaces(def)),
        ("mode", shown_choice(MODES, mode)),
        ("magnitude", number(*magnitude)),
        ("axis", choice_value(axis)),
        (
            "axisOrigin",
            sel_val(axis_origin.map(point_text).into_iter().collect()),
        ),
        ("rangeMin", number(*range_min)),
        ("rangeMax", number(*range_max)),
    ]);
    if let Some([u, v, w]) = lattice_counts {
        let counts = [("latticeU", u), ("latticeV", v), ("latticeW", w)];
        shown.extend(panel_map(
            counts.map(|(id, count)| (id, number(*count as f64))),
        ));
    }
    shown
}

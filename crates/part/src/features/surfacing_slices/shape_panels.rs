// SPDX-License-Identifier: GPL-2.0-only
//! The panels of the control-vertex sculpt and the surface deform as API arguments (#4308).
use super::{
    cut_panels::shown_tool,
    panel_parts::{choice, number, operation, quantity, shown_choice, shown_surfaces, surfaces},
};
use crate::{
    feature::surfacing_feature::{
        CvSculptOffset, CvSculptReach, SurfacingDeformKind, SurfacingOperation,
    },
    features::{
        field::note,
        panel_input::{PanelInput, PanelRequest, point_text},
        spec::prelude::*,
    },
    surfacing::cv_edit::ProportionalFalloff,
};
use oblikovati_api::wire::featureargs::{KIND_CV_SCULPT, KIND_DEFORM};
use serde_json::{Value, json};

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

const SYMMETRY: &str = "symmetryPlane";
/// Without a value the vertex keeps its weight.
const WEIGHT: &str = "weight";
/// Only the selected vertex moves.
const NO_FALLOFF: &str = "None";
const FALLOFF_OPTS: &[&str] = &[NO_FALLOFF, "Linear", "Smooth", "Bell"];
const FALLOFFS: &[(&str, &str)] = &[
    (NO_FALLOFF, ""),
    ("Linear", "linear"),
    ("Smooth", "smooth"),
    ("Bell", "bell"),
];

/// The radius has an effect only when the neighbours follow the selected vertex.
pub(crate) fn sculpt_shows(field: &str, falloff: &str) -> bool {
    field != "falloffRadius" || falloff != NO_FALLOFF
}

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
        choice("falloff", "Falloff", FALLOFF_OPTS, NO_FALLOFF),
        quantity("falloffRadius", "Falloff Radius", Dimension::Length, "3 cm"),
        FieldBlueprint::Selector {
            id: SYMMETRY,
            label: "Symmetry Plane",
            kind: SelectorKind::WorkPlane,
            min_count: 0,
            max_count: Some(1),
        },
        note(WEIGHT, "Weight"),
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

fn moved_vertex(input: &mut PanelInput<'_>) -> Result<Value, DomainError> {
    let mut moved = json!({
        "u": vertex(input, "u")?,
        "v": vertex(input, "v")?,
        "delta": [0.0, 0.0, 0.0],
        "deltaExpr": [
            input.expression("deltaU")?,
            input.expression("deltaV")?,
            input.expression("deltaN")?,
        ],
    });
    if let Some(weight) = input.note(WEIGHT)? {
        moved["weight"] = json!(input.evaluate(WEIGHT, &weight)?.value);
    }
    Ok(moved)
}

pub(super) fn sculpt_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let moved = moved_vertex(input)?;
    let mut args = json!({
        "targetFaceKey": target(input)?,
        "deltas": [moved],
        "symmetryWorkPlaneRef": input.plane_links(SYMMETRY)?.first(),
    });
    let shape = input.choice_as("falloff", FALLOFFS)?;
    if shape.is_empty() {
        input.not_applicable(&["falloffRadius"]);
    } else {
        args["falloff"] = json!({ "shape": shape, "radius": input.expression("falloffRadius")? });
    }
    Ok(PanelRequest::feature(KIND_CV_SCULPT, args))
}

fn deform_lattice_counts(mode: &str, input: &mut PanelInput<'_>) -> Result<[u32; 3], DomainError> {
    if mode != "lattice" {
        input.not_applicable(&["latticeU", "latticeV", "latticeW"]);
        return Ok([0, 0, 0]);
    }
    Ok([
        input.count("latticeU")?,
        input.count("latticeV")?,
        input.count("latticeW")?,
    ])
}

pub(super) fn deform_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let mode = input.choice_as("mode", MODES)?;
    let axis = input.choice("axis")?;
    let axis = AXES
        .iter()
        .position(|name| *name == axis)
        .ok_or_else(|| input.refuse("axis", "X, Y, or Z"))?;
    let counts = deform_lattice_counts(mode, input)?;
    let args = json!({
        "targetBodyKey": target(input)?,
        "mode": mode,
        "axis": DIRECTIONS[axis],
        "axisOrigin": input.points("axisOrigin")?.first(),
        "magnitude": input.expression("magnitude")?,
        "rangeMin": input.expression("rangeMin")?,
        "rangeMax": input.expression("rangeMax")?,
        "latticeCounts": counts,
    });
    Ok(PanelRequest::feature(KIND_DEFORM, args))
}

/// A sculpt that moves several vertices shows nothing, and the edit then refuses it.
pub(super) fn hydrate_sculpt(def: &PartFeatureDefinition, _: &PartDocument) -> InitialPanelValues {
    let Some(SurfacingOperation::CvSculpt {
        offsets, falloff, ..
    }) = operation(def)
    else {
        return InitialPanelValues::new();
    };
    let [moved] = offsets.as_slice() else {
        return InitialPanelValues::new();
    };
    let mut shown = shown_offset(moved);
    shown.insert("surfaces".into(), shown_surfaces(def));
    shown.insert(SYMMETRY.into(), shown_tool(def));
    shown.extend(falloff.map(shown_reach).into_iter().flatten());
    shown
}

fn shown_offset(moved: &CvSculptOffset) -> InitialPanelValues {
    let [along_u, along_v, along_normal] = moved.delta_uvn;
    let weight = moved.weight.map(|value| value.to_string());
    panel_map([
        (WEIGHT, PanelValue::Text(weight.unwrap_or_default())),
        ("u", number(moved.u_index as f64)),
        ("v", number(moved.v_index as f64)),
        ("deltaU", expr_val(along_u, "cm")),
        ("deltaV", expr_val(along_v, "cm")),
        ("deltaN", expr_val(along_normal, "cm")),
    ])
}

fn shown_reach(reach: CvSculptReach) -> InitialPanelValues {
    let shape = match reach.shape {
        ProportionalFalloff::Linear => "linear",
        ProportionalFalloff::Smooth => "smooth",
        ProportionalFalloff::Bell => "bell",
    };
    panel_map([
        ("falloff", shown_choice(FALLOFFS, shape)),
        ("falloffRadius", expr_val(reach.radius, "cm")),
    ])
}

fn deform_mode_name(kind: SurfacingDeformKind) -> &'static str {
    match kind {
        SurfacingDeformKind::Bend => "bend",
        SurfacingDeformKind::Twist => "twist",
        SurfacingDeformKind::Taper => "taper",
        SurfacingDeformKind::Stretch => "stretch",
        SurfacingDeformKind::LatticeFfd => "lattice",
    }
}

fn deform_panel_values(
    def: &PartFeatureDefinition,
    kind: SurfacingDeformKind,
    axis: u8,
    axis_origin: Option<[f64; 3]>,
    (magnitude, range_min, range_max): (f64, f64, f64),
) -> InitialPanelValues {
    let axis = AXES.get(usize::from(axis)).copied().unwrap_or_default();
    let origin = sel_val(axis_origin.map(point_text).into_iter().collect());
    panel_map([
        ("surfaces", shown_surfaces(def)),
        ("mode", shown_choice(MODES, deform_mode_name(kind))),
        ("magnitude", number(magnitude)),
        ("axis", choice_value(axis)),
        ("axisOrigin", origin),
        ("rangeMin", number(range_min)),
        ("rangeMax", number(range_max)),
    ])
}

fn extend_lattice_counts(shown: &mut InitialPanelValues, counts: Option<[usize; 3]>) {
    let Some([u, v, w]) = counts else {
        return;
    };
    let entries = [("latticeU", u), ("latticeV", v), ("latticeW", w)];
    shown.extend(panel_map(entries.map(|(id, c)| (id, number(c as f64)))));
}

pub(super) fn hydrate_deform(def: &PartFeatureDefinition, _: &PartDocument) -> InitialPanelValues {
    match operation(def) {
        Some(SurfacingOperation::DeformSurface {
            kind,
            magnitude,
            axis,
            axis_origin,
            range_min,
            range_max,
            lattice_counts,
            ..
        }) => {
            let range = (*magnitude, *range_min, *range_max);
            let mut shown = deform_panel_values(def, *kind, *axis, *axis_origin, range);
            extend_lattice_counts(&mut shown, *lattice_counts);
            shown
        }
        _ => InitialPanelValues::new(),
    }
}

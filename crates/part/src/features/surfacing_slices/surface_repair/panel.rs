// SPDX-License-Identifier: GPL-2.0-only
//! The panels of Untrim Surface and Edit Mesh, and their requests.
use super::{
    super::panel_parts::{
        choice, number, operation, quantity, shown_choice, shown_surfaces, surfaces,
    },
    KIND_EDIT_MESH, KIND_UNTRIM, OFFSET_OUTPUTS, QUALITIES, STAGES,
    mesh_tools::{BOUNDARIES, MESH_TOOLS, TOOL_LABELS, chosen_tool},
};
use crate::{
    feature::surfacing_feature::{
        FLAT_PATCH, OFFSET_SHELL, SurfacingMeshKind, SurfacingOperation, mesh_of_body,
    },
    features::{
        panel_input::{PanelInput, PanelRequest},
        spec::{open_section, prelude::*},
        wire_surfacing_refs::{live_snapshot, surface_reference_in},
    },
    surfacing::mesh::{TriangleMesh, border_loops, weld_duplicate_vertices},
    tolerances::GEOMETRIC_COINCIDENCE_TOL,
};
use oblikovati_api::wire::featureargs::{KIND_CV_CURVE, SurfacingEntityRef};
use oblikovati_command_core::PanelControlSpec;
use serde_json::{Value, json};

pub(super) const UNTRIM: &[SectionBlueprint] = &[open_section(
    "untrim_surface",
    "Untrim Surface",
    &[
        surfaces("Trimmed Surface", 1, 1),
        choice("stages", "Trims to Remove", &["All", "Last"], "All"),
    ],
)];

/// A button that gives each setting its first value. The selection and the operation stay.
const RESET: FieldBlueprint = FieldBlueprint::Button {
    id: "reset",
    label: "Reset",
    press: |values| {
        values.retain(|field, value| {
            field == "operation" || matches!(value, PanelValue::Selection(_))
        })
    },
};

/// The button of an operation does the same as OK, and the operation gives its text.
const ACCEPT: FieldBlueprint = FieldBlueprint::Button {
    id: PanelControlSpec::ACCEPT,
    label: "",
    press: |_| {},
};

pub(super) const EDIT_MESH: &[SectionBlueprint] = &[open_section(
    "edit_mesh",
    "Edit Mesh",
    &[
        FieldBlueprint::Selector {
            id: "surfaces",
            label: "Mesh or Surface",
            kind: SelectorKind::Face,
            min_count: 1,
            max_count: None,
        },
        choice("operation", "Operation", TOOL_LABELS, "Convert"),
        choice("quality", "Quality", &["Faired", "Flat"], "Faired"),
        quantity("holeSize", "Maximum Hole Size", Dimension::Unitless, "150"),
        quantity("passes", "Smoothing Passes", Dimension::Unitless, "3"),
        quantity("strength", "Strength", Dimension::Unitless, "0.5"),
        quantity("triangles", "Triangles", Dimension::Unitless, "100"),
        quantity("distance", "Distance", Dimension::Length, "10 mm"),
        choice("output", "Output", &["Solid", "Offset"], "Solid"),
        quantity("weldTolerance", "Tolerance", Dimension::Length, "0.01 mm"),
        quantity("stitchTolerance", "Tolerance", Dimension::Length, "0.5 mm"),
        RESET,
        ACCEPT,
    ],
)];

/// The fields that an operation can have, without the buttons.
const SETTINGS: &[&str] = &[
    "quality",
    "holeSize",
    "passes",
    "strength",
    "triangles",
    "distance",
    "output",
    "weldTolerance",
    "stitchTolerance",
];

fn target(input: &mut PanelInput<'_>) -> Result<Value, DomainError> {
    input.single_pick("surfaces")?;
    Ok(json!(input.surfaces("surfaces")?.remove(0)))
}

pub(super) fn untrim_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let stages = input.choice_as("stages", STAGES)?;
    let args = json!({ "surface": target(input)?, "stages": stages });
    Ok(PanelRequest::feature(KIND_UNTRIM, args))
}

pub(super) fn mesh_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let name = input.choice_as("operation", MESH_TOOLS)?;
    let tool = chosen_tool(input.values());
    input.not_applicable(SETTINGS);
    if name == BOUNDARIES {
        return boundary_curves(input);
    }
    let mut args = match name {
        "merge" => json!({ "surfaces": input.surfaces("surfaces")? }),
        _ => json!({ "surface": target(input)? }),
    };
    args["operation"] = json!(name);
    for field in tool.fields {
        add_setting(field, input, &mut args)?;
    }
    Ok(PanelRequest::feature(KIND_EDIT_MESH, args))
}

fn add_setting(
    field: &'static str,
    input: &mut PanelInput<'_>,
    args: &mut Value,
) -> Result<(), DomainError> {
    let (key, value) = match field {
        "quality" => (field, json!(input.choice_as(field, QUALITIES)?)),
        "output" => (field, json!(input.choice_as(field, OFFSET_OUTPUTS)?)),
        "holeSize" => (field, json!(hole_size(input)?)),
        "strength" => (field, json!(input.number(field)?)),
        "passes" | "triangles" => (field, json!(input.count(field)?)),
        "distance" => (field, json!(input.expression(field)?)),
        "weldTolerance" | "stitchTolerance" => ("tolerance", json!(input.expression(field)?)),
        _ => return Ok(()),
    };
    args[key] = value;
    Ok(())
}

/// The largest number of edges of a hole that is filled. A hole fill of an older version has zero,
/// which is no limit.
fn hole_size(input: &mut PanelInput<'_>) -> Result<u32, DomainError> {
    match input.number("holeSize")? {
        0.0 => Ok(0),
        _ => input.count("holeSize"),
    }
}

/// One closed curve of degree 1 for each border of the mesh. The curves have no link to the mesh.
fn boundary_curves(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let mesh = picked_mesh(input)?;
    let loops = border_loops(&mesh).map_err(|cause| input.refuse("surfaces", cause))?;
    let curve = |border: Vec<usize>| {
        let closed = border.iter().chain(border.first());
        let points: Vec<[f64; 3]> = closed.map(|at| mesh.vertices[*at]).collect();
        PanelRequest::feature(KIND_CV_CURVE, json!({ "points": points, "degree": 1 }))
    };
    let mut curves = loops.into_iter().map(curve);
    let first = curves.next();
    let first = first.ok_or_else(|| input.refuse("surfaces", "a mesh with a border"))?;
    Ok(first.and(curves.collect()))
}

/// The selected mesh, with one vertex for each place.
fn picked_mesh(input: &mut PanelInput<'_>) -> Result<TriangleMesh, DomainError> {
    input.single_pick("surfaces")?;
    let selector = SurfacingEntityRef {
        reference_key: input.surfaces("surfaces")?.remove(0),
        ..Default::default()
    };
    let surface = surface_reference_in((input.doc, input.part), &selector, "surfaces")?;
    let sources = live_snapshot(input.doc, input.part, &[]);
    let mesh = mesh_of_body(&sources, &surface, input.doc.first_rolled_back());
    let mesh = mesh.map_err(|cause| input.refuse("surfaces", cause))?;
    weld_duplicate_vertices(&mesh, GEOMETRIC_COINCIDENCE_TOL)
        .map_err(|cause| input.refuse("surfaces", cause))
}

pub(super) fn show_untrim(def: &PartFeatureDefinition, _: &PartDocument) -> InitialPanelValues {
    let stages = match operation(def) {
        Some(SurfacingOperation::UntrimSurface {
            last_only: true, ..
        }) => "last",
        _ => "all",
    };
    panel_map([
        ("surfaces", shown_surfaces(def)),
        ("stages", shown_choice(STAGES, stages)),
    ])
}

pub(super) fn show_mesh(def: &PartFeatureDefinition, _: &PartDocument) -> InitialPanelValues {
    let Some(SurfacingOperation::MeshSurface {
        kind,
        iterations,
        factor,
        ..
    }) = operation(def)
    else {
        return InitialPanelValues::new();
    };
    let Some((tool, mut shown)) = mesh_tool(*kind, *iterations, *factor) else {
        return InitialPanelValues::new();
    };
    shown.extend(panel_map([
        ("surfaces", shown_surfaces(def)),
        ("operation", shown_choice(MESH_TOOLS, tool)),
    ]));
    shown
}

/// The tool in the panel, and the values that it uses.
fn mesh_tool(
    kind: SurfacingMeshKind,
    iterations: u32,
    factor: f64,
) -> Option<(&'static str, InitialPanelValues)> {
    let count = number(f64::from(iterations));
    let smooth = || panel_map([("passes", count.clone()), ("strength", number(factor))]);
    Some(match kind {
        SurfacingMeshKind::NurbsToMesh => ("convert", InitialPanelValues::new()),
        SurfacingMeshKind::MeshHoleFill => ("fillHoles", shown_fill(iterations, factor)),
        SurfacingMeshKind::MeshSmooth => ("smooth", smooth()),
        SurfacingMeshKind::MeshReduce => ("reduce", panel_map([("triangles", count)])),
        SurfacingMeshKind::MeshOffset => ("offset", shown_offset(iterations, factor)),
        SurfacingMeshKind::MeshWeld => ("weld", tolerance("weldTolerance", factor)),
        SurfacingMeshKind::MeshStitch => ("stitch", tolerance("stitchTolerance", factor)),
        SurfacingMeshKind::MeshMerge => ("merge", InitialPanelValues::new()),
        SurfacingMeshKind::FitNurbsFromMesh => return None,
    })
}

fn tolerance(field: &'static str, distance: f64) -> InitialPanelValues {
    panel_map([(field, expr_val(distance, "cm"))])
}

fn shown_fill(edges: u32, factor: f64) -> InitialPanelValues {
    let quality = if factor == FLAT_PATCH {
        "flat"
    } else {
        "faired"
    };
    panel_map([
        ("quality", shown_choice(QUALITIES, quality)),
        ("holeSize", number(f64::from(edges))),
    ])
}

fn shown_offset(output: u32, distance: f64) -> InitialPanelValues {
    let output = if output == OFFSET_SHELL {
        "solid"
    } else {
        "offset"
    };
    panel_map([
        ("distance", expr_val(distance, "cm")),
        ("output", shown_choice(OFFSET_OUTPUTS, output)),
    ])
}

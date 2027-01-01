// SPDX-License-Identifier: GPL-2.0-only
//! The panels of Untrim Surface and Edit Mesh, and their requests.
use super::{
    super::panel_parts::{
        choice, number, operation, quantity, shown_choice, shown_surfaces, surfaces,
    },
    KIND_EDIT_MESH, KIND_UNTRIM, MESH_TOOLS, OFFSET_OUTPUTS, STAGES,
};
use crate::{
    feature::surfacing_feature::{OFFSET_SHELL, SurfacingMeshKind, SurfacingOperation},
    features::{
        panel_input::{PanelInput, PanelRequest},
        spec::{open_section, prelude::*},
    },
};
use serde_json::{Value, json};

pub(super) const UNTRIM: &[SectionBlueprint] = &[open_section(
    "untrim_surface",
    "Untrim Surface",
    &[
        surfaces("Trimmed Surface", 1, 1),
        choice("stages", "Trims to Remove", &["All", "Last"], "All"),
    ],
)];

const TOOL_LABELS: &[&str] = &["Convert", "Fill Holes", "Smooth", "Reduce", "Offset"];

pub(super) const EDIT_MESH: &[SectionBlueprint] = &[open_section(
    "edit_mesh",
    "Edit Mesh",
    &[
        surfaces("Mesh or Surface", 1, 1),
        choice("operation", "Operation", TOOL_LABELS, "Convert"),
        quantity("passes", "Smoothing Passes", Dimension::Unitless, "3"),
        quantity("strength", "Strength", Dimension::Unitless, "0.5"),
        quantity("triangles", "Triangles", Dimension::Unitless, "100"),
        quantity("distance", "Distance", Dimension::Length, "10 mm"),
        choice("output", "Output", &["Solid", "Offset"], "Solid"),
    ],
)];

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
    let tool = input.choice_as("operation", MESH_TOOLS)?;
    let mut args = json!({ "surface": target(input)?, "operation": tool });
    let unused = fill_mesh_args(tool, input, &mut args)?;
    input.not_applicable(unused);
    Ok(PanelRequest::feature(KIND_EDIT_MESH, args))
}

fn fill_mesh_args(
    tool: &str,
    input: &mut PanelInput<'_>,
    args: &mut Value,
) -> Result<&'static [&'static str], DomainError> {
    match tool {
        "smooth" => fill_smooth_args(input, args),
        "reduce" => {
            args["triangles"] = json!(input.count("triangles")?);
            Ok(&["passes", "strength", "distance", "output"])
        }
        "offset" => {
            args["distance"] = json!(input.expression("distance")?);
            args["output"] = json!(input.choice_as("output", OFFSET_OUTPUTS)?);
            Ok(&["passes", "strength", "triangles"])
        }
        _ => Ok(&["passes", "strength", "triangles", "distance", "output"]),
    }
}

fn fill_smooth_args(
    input: &mut PanelInput<'_>,
    args: &mut Value,
) -> Result<&'static [&'static str], DomainError> {
    args["passes"] = json!(input.count("passes")?);
    args["strength"] = json!(input.number("strength")?);
    Ok(&["triangles", "distance", "output"])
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
        SurfacingMeshKind::MeshHoleFill => ("fillHoles", InitialPanelValues::new()),
        SurfacingMeshKind::MeshSmooth => ("smooth", smooth()),
        SurfacingMeshKind::MeshReduce => ("reduce", panel_map([("triangles", count)])),
        SurfacingMeshKind::MeshOffset => ("offset", shown_offset(iterations, factor)),
        SurfacingMeshKind::FitNurbsFromMesh => return None,
    })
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

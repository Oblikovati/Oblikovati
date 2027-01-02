// SPDX-License-Identifier: GPL-2.0-only
//! The panels of Untrim Surface and Edit Mesh, and their requests.
use super::{
    super::panel_parts::{
        choice, number, operation, quantity, shown_choice, shown_surfaces, surfaces, toggle,
    },
    KIND_EDIT_MESH, KIND_UNTRIM, OFFSET_OUTPUTS, QUALITIES, STAGES, bridge,
    curves::{boundary_curves, crossing_curves},
    cut,
    mesh_tools::{BOUNDARIES, INTERSECT, MESH_TOOLS, TOOL_LABELS, chosen_tool},
    position, reduce, region_fields, repair, result_map, smooth, subset,
};
use crate::{
    feature::surfacing_feature::{
        FLAT_PATCH, MeshToolInputs, OFFSET_SHELL, SurfacingMeshKind, SurfacingOperation,
    },
    features::{
        field::{note, one_pick},
        panel_input::{PanelInput, PanelRequest},
        spec::{open_section, prelude::*},
    },
};
use oblikovati_command_core::PanelControlSpec;
use serde_json::{Value, json};

/// The holes that a patch fills.
pub(crate) const BORDERS: &str = "borders";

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

/// A button that the panel window itself uses, thus it changes no value.
const fn window_button(id: &'static str, label: &'static str) -> FieldBlueprint {
    let press = |_: &mut InitialPanelValues| {};
    FieldBlueprint::Button { id, label, press }
}

/// The fields that are the first ones of each operation, and those with a small group.
const COMMON: &[FieldBlueprint] = &[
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
    quantity("distance", "Distance", Dimension::Length, "10 mm"),
    choice("output", "Output", &["Solid", "Offset"], "Solid"),
    quantity("weldTolerance", "Tolerance", Dimension::Length, "0.01 mm"),
    quantity("stitchTolerance", "Tolerance", Dimension::Length, "0.5 mm"),
    quantity(
        "patchTolerance",
        "Stitch tolerance",
        Dimension::Length,
        "0.5 mm",
    ),
    quantity(
        "maxEdgeLength",
        "Max edge length",
        Dimension::Length,
        "10 mm",
    ),
    quantity("component", "Component (0 = all)", Dimension::Unitless, "0"),
    one_pick(cut::CURVE, "Curves", SelectorKind::Curve),
    toggle(cut::KEEP_HISTORY, "Keep intersection history", true),
    // The holes that an edited patch fills, and the direction of an edited cut, have no control.
    note(BORDERS, "Borders"),
    note(cut::DIRECTION, "Direction"),
    // A feature that is one region of a cut keeps the number of it here, which has no control.
    FieldBlueprint::Text {
        id: cut::PIECE,
        label: "Piece",
        required: false,
    },
];

/// The button of an operation does the same as OK, and the operation gives its text.
const BUTTONS: &[FieldBlueprint] = &[
    RESET,
    position::UNDO_BUTTON,
    window_button(PanelControlSpec::PREVIEW, "Patch View"),
    window_button(PanelControlSpec::ACCEPT, ""),
    window_button(PanelControlSpec::DONE, "Done"),
];

const GROUPS: &[&[FieldBlueprint]] = &[
    COMMON,
    reduce::ROWS,
    smooth::ROWS,
    region_fields::ROWS,
    result_map::ROWS,
    repair::ROWS,
    region_fields::STEP_BUTTONS,
    subset::ROWS,
    bridge::ROWS,
    position::ROWS,
    BUTTONS,
];

const FIELD_COUNT: usize = {
    let (mut count, mut group) = (0, 0);
    while group < GROUPS.len() {
        count += GROUPS[group].len();
        group += 1;
    }
    count
};

const ALL_FIELDS: [FieldBlueprint; FIELD_COUNT] = {
    let mut all = [RESET; FIELD_COUNT];
    let (mut next, mut group) = (0, 0);
    while group < GROUPS.len() {
        let mut at = 0;
        while at < GROUPS[group].len() {
            all[next] = GROUPS[group][at];
            (next, at) = (next + 1, at + 1);
        }
        group += 1;
    }
    all
};

pub(super) const EDIT_MESH: &[SectionBlueprint] = &[
    open_section("edit_mesh", "Edit Mesh", &ALL_FIELDS),
    position::ADVANCED,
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
    // Each operation reads only its own fields, and the view uses the settings of the map.
    let others = ALL_FIELDS.iter().chain(position::ADVANCED.fields);
    let others = others.map(|field| field.id()).skip(2);
    input.not_applicable(&others.collect::<Vec<_>>());
    match name {
        BOUNDARIES => boundary_curves(input),
        INTERSECT => crossing_curves(input),
        bridge::BRIDGE => bridge::request(input),
        cut::CUT | subset::SUBSET | subset::DELETE_REGION | position::POSITION => {
            one_mesh_request(input, name)
        }
        _ => edit_request(input, name, tool.fields),
    }
}

/// The tools that read the other inputs for one mesh themselves.
fn one_mesh_request(input: &mut PanelInput<'_>, name: &str) -> Result<PanelRequest, DomainError> {
    let surface = target(input)?;
    match name {
        cut::CUT => cut::cut_request(input, surface),
        subset::SUBSET => subset::request(input, surface),
        position::POSITION => position::request(input, surface),
        _ => subset::delete_request(input, surface),
    }
}

fn edit_request(
    input: &mut PanelInput<'_>,
    name: &str,
    fields: &[&'static str],
) -> Result<PanelRequest, DomainError> {
    let mut args = match name {
        "merge" => json!({ "operation": name, "surfaces": input.surfaces("surfaces")? }),
        _ => json!({ "operation": name, "surface": target(input)? }),
    };
    if name == "patch" {
        args[BORDERS] = json!(chosen_borders(input)?);
    }
    match name {
        "repair" => repair::add_settings(input, &mut args)?,
        "reduce" => reduce::add_limit(input, &mut args)?,
        "smooth" => smooth::add_settings(input, &mut args)?,
        _ => add_settings(fields, input, &mut args)?,
    }
    Ok(PanelRequest::feature(KIND_EDIT_MESH, args))
}

/// The numbers of the borders that an edited feature uses; `None` is all of them.
///
/// Example: `args["borders"] = json!(chosen_borders(input)?);`
pub(crate) fn chosen_borders(
    input: &mut PanelInput<'_>,
) -> Result<Option<Vec<usize>>, DomainError> {
    let Some(text) = input.note(BORDERS)? else {
        return Ok(None);
    };
    let numbers = text.split(',').map(|number| number.trim().parse());
    let numbers = numbers.collect::<Result<_, _>>();
    numbers
        .map(Some)
        .map_err(|cause| input.refuse(BORDERS, cause))
}

fn add_settings(
    fields: &[&'static str],
    input: &mut PanelInput<'_>,
    args: &mut Value,
) -> Result<(), DomainError> {
    let mut fields = fields.iter();
    fields.try_for_each(|field| add_setting(field, input, args))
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
        "component" => (field, json!(component(input)?)),
        "distance" | "maxEdgeLength" => (field, json!(input.expression(field)?)),
        _ if field.ends_with("Tolerance") => ("tolerance", json!(input.expression(field)?)),
        _ => return Ok(()),
    };
    args[key] = value;
    Ok(())
}

/// The number of the component from 1, and 0 for all components.
fn component(input: &mut PanelInput<'_>) -> Result<u32, DomainError> {
    match input.number("component")? {
        0.0 => Ok(0),
        _ => input.count("component"),
    }
}

/// The largest number of edges of a hole that is filled. A hole fill of an older version has zero,
/// which is no limit.
fn hole_size(input: &mut PanelInput<'_>) -> Result<u32, DomainError> {
    match input.number("holeSize")? {
        0.0 => Ok(0),
        _ => input.count("holeSize"),
    }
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
    let Some((tool, mut shown)) = shown_tool(def) else {
        return InitialPanelValues::new();
    };
    shown.extend(panel_map([("operation", shown_choice(MESH_TOOLS, tool))]));
    // A position shows its second source in a field of its own.
    let meshes = || shown_surfaces(def);
    shown.entry("surfaces".into()).or_insert_with(meshes);
    shown
}

fn shown_tool(def: &PartFeatureDefinition) -> Option<(&'static str, InitialPanelValues)> {
    let SurfacingOperation::MeshSurface {
        kind,
        iterations,
        factor,
        inputs,
        ..
    } = operation(def)?
    else {
        return None;
    };
    match kind {
        SurfacingMeshKind::MeshCut => Some((cut::CUT, cut::shown(def, inputs))),
        SurfacingMeshKind::MeshSubset => Some((subset::SUBSET, subset::shown(def, inputs))),
        SurfacingMeshKind::MeshBridge => Some((bridge::BRIDGE, bridge::shown(inputs))),
        SurfacingMeshKind::MeshPosition => Some((position::POSITION, position::shown(def, inputs))),
        _ => mesh_tool(*kind, (*iterations, *factor), inputs),
    }
}

/// The tool in the panel, and the values that it uses.
fn mesh_tool(
    kind: SurfacingMeshKind,
    (iterations, factor): (u32, f64),
    inputs: &MeshToolInputs,
) -> Option<(&'static str, InitialPanelValues)> {
    use SurfacingMeshKind as K;
    Some(match kind {
        K::NurbsToMesh | K::MeshMerge => (unset_tool(kind), InitialPanelValues::new()),
        K::MeshHoleFill => ("fillHoles", shown_fill(iterations, factor)),
        K::MeshSmooth => ("smooth", shown_smooth((iterations, factor), inputs)),
        K::MeshReduce => ("reduce", shown_reduce((iterations, factor), inputs)),
        K::MeshOffset => ("offset", shown_offset(iterations, factor)),
        K::MeshWeld => ("weld", tolerance("weldTolerance", factor)),
        K::MeshStitch => ("stitch", tolerance("stitchTolerance", factor)),
        K::MeshReverse => ("reverse", shown_component(inputs)),
        K::MeshRepair => ("repair", repair::shown(inputs)),
        K::MeshPatch => ("patch", shown_patch(factor, inputs)),
        _ => return None,
    })
}

fn shown_reduce(limits: (u32, f64), inputs: &MeshToolInputs) -> InitialPanelValues {
    reduce::shown(limits, inputs.percent)
}

/// The name of a tool without values.
fn unset_tool(kind: SurfacingMeshKind) -> &'static str {
    match kind {
        SurfacingMeshKind::MeshMerge => "merge",
        _ => "convert",
    }
}

fn shown_smooth((passes, strength): (u32, f64), inputs: &MeshToolInputs) -> InitialPanelValues {
    let passes = number(f64::from(passes));
    let mut shown = panel_map([("passes", passes), ("strength", number(strength))]);
    shown.extend(smooth::shown(&inputs.smooth));
    shown
}

/// The panel counts the components from 1, and 0 is all of them.
fn shown_component(inputs: &MeshToolInputs) -> InitialPanelValues {
    let component = inputs.shell.map_or(0, |shell| shell + 1);
    panel_map([("component", number(component as f64))])
}

fn shown_patch(longest: f64, inputs: &MeshToolInputs) -> InitialPanelValues {
    panel_map([
        ("maxEdgeLength", expr_val(longest, "cm")),
        ("patchTolerance", expr_val(inputs.tolerance, "cm")),
        (BORDERS, shown_borders(&inputs.borders)),
    ])
}

/// The text that [`chosen_borders`] reads.
///
/// Example: `shown_borders(&[0, 2])` is the text "0,2".
pub(crate) fn shown_borders(numbers: &[usize]) -> PanelValue {
    let numbers = numbers.iter().map(ToString::to_string);
    PanelValue::Text(numbers.collect::<Vec<_>>().join(","))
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

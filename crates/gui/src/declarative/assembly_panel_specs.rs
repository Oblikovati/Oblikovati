// SPDX-License-Identifier: GPL-2.0-only
//! Populated declarative [`PropertyPanelSpec`] definitions for every [`AssemblyPanelKind`] (#4302).

use super::AssemblyPanelKind;
use oblikovati_command_core::{
    PanelControlSpec, PanelSection, PropertyPanelSpec, SelectorKind, ToolLaunchMode,
};
use oblikovati_foundation::Dimension;

/// Build a populated [`PropertyPanelSpec`] with real controls for `kind` and `mode`.
pub(super) fn build_assembly_panel_spec(
    kind: AssemblyPanelKind,
    mode: ToolLaunchMode,
) -> PropertyPanelSpec {
    let title = match mode {
        ToolLaunchMode::Create => kind.title().to_owned(),
        ToolLaunchMode::Edit { .. } => format!("Edit {}", kind.title()),
    };
    let mut spec = PropertyPanelSpec::new(kind.command_id(), title);
    spec.sections = sections_for_kind(kind);
    spec
}

fn sections_for_kind(kind: AssemblyPanelKind) -> Vec<PanelSection> {
    match kind {
        AssemblyPanelKind::Place => place_sections(),
        AssemblyPanelKind::Constraint => constraint_sections(),
        AssemblyPanelKind::Joint => joint_sections(),
        AssemblyPanelKind::Pattern => pattern_sections(),
        AssemblyPanelKind::Mirror => mirror_sections(),
        AssemblyPanelKind::Copy => copy_sections(),
        AssemblyPanelKind::Bom => bom_sections(),
        AssemblyPanelKind::FreeMove => free_move_sections(),
        AssemblyPanelKind::FreeRotate => free_rotate_sections(),
        AssemblyPanelKind::Replace => replace_sections(),
        AssemblyPanelKind::Shrinkwrap => shrinkwrap_sections(),
        AssemblyPanelKind::InPlaceEdit => in_place_edit_sections(),
        AssemblyPanelKind::Simplify => simplify_sections(),
        AssemblyPanelKind::ExpressMode => express_mode_sections(),
    }
}

fn section(id: &str, title: &str, controls: Vec<PanelControlSpec>) -> PanelSection {
    PanelSection {
        id: id.into(),
        title: title.into(),
        collapsed: false,
        controls,
    }
}

fn selector(
    id: &str,
    label: &str,
    kind: SelectorKind,
    min: usize,
    max: Option<usize>,
) -> PanelControlSpec {
    PanelControlSpec::Selector {
        id: id.into(),
        label: label.into(),
        kind,
        min_count: min,
        max_count: max,
        selected_count: 0,
    }
}

fn quantity(id: &str, label: &str, dimension: Dimension, expression: &str) -> PanelControlSpec {
    PanelControlSpec::QuantityInput {
        id: id.into(),
        label: label.into(),
        dimension,
        expression: expression.into(),
        parameter_menu: true,
    }
}

fn choice(id: &str, label: &str, options: &[&str], selected: &str) -> PanelControlSpec {
    PanelControlSpec::EnumChoice {
        id: id.into(),
        label: label.into(),
        options: options.iter().map(|&s| s.to_owned()).collect(),
        selected: selected.into(),
        radio: false,
    }
}

fn toggle(id: &str, label: &str, checked: bool) -> PanelControlSpec {
    PanelControlSpec::Toggle {
        id: id.into(),
        label: label.into(),
        checked,
    }
}

fn text_input(id: &str, label: &str, value: &str, required: bool) -> PanelControlSpec {
    PanelControlSpec::TextInput {
        id: id.into(),
        label: label.into(),
        value: value.into(),
        required,
    }
}

fn place_sections() -> Vec<PanelSection> {
    vec![section(
        "place",
        "Component",
        vec![
            text_input("component_path", "Component File", "", true),
            toggle("grounded", "Place Grounded at Origin", false),
        ],
    )]
}

const CONSTRAINT_TYPE_OPTIONS: &[&str] = &["Mate", "Flush", "Angle", "Tangent", "Insert"];

fn constraint_sections() -> Vec<PanelSection> {
    constraint_sections_for_type("Mate")
}

/// Constraint panel sections whose `type` choice is `constraint_type`.
pub(super) fn constraint_sections_for_type(constraint_type: &str) -> Vec<PanelSection> {
    let geometry = constraint_geometry(constraint_type);
    vec![section(
        "constraint",
        "Constraint",
        vec![
            choice("type", "Type", CONSTRAINT_TYPE_OPTIONS, constraint_type),
            selector("first_ref", "Selection 1", geometry, 1, Some(1)),
            selector("second_ref", "Selection 2", geometry, 1, Some(1)),
            constraint_offset_control(constraint_type),
        ],
    )]
}

/// What a constraint connects: an insert goes from edge to edge, and each other type uses faces.
pub(super) fn constraint_geometry(constraint_type: &str) -> SelectorKind {
    if constraint_type == "Insert" {
        SelectorKind::Edge
    } else {
        SelectorKind::Face
    }
}

/// Default `(label, dimension, expression)` for the Constraint panel `offset` control.
pub(super) fn constraint_offset_defaults(
    constraint_type: &str,
) -> (&'static str, Dimension, &'static str) {
    if constraint_type == "Angle" {
        ("Angle", Dimension::Angle, "0 deg")
    } else {
        ("Offset", Dimension::Length, "0 mm")
    }
}

/// `offset` quantity typed as an angle for `Angle` constraints and a length otherwise.
fn constraint_offset_control(constraint_type: &str) -> PanelControlSpec {
    let (label, dimension, expr) = constraint_offset_defaults(constraint_type);
    quantity("offset", label, dimension, expr)
}

const JOINT_TYPE_OPTIONS: &[&str] = &[
    "Automatic",
    "Rigid",
    "Rotational",
    "Slider",
    "Cylindrical",
    "Planar",
    "Ball",
];

fn joint_sections() -> Vec<PanelSection> {
    vec![section(
        "joint",
        "Connection",
        vec![
            choice("type", "Type", JOINT_TYPE_OPTIONS, "Automatic"),
            selector("origin_one", "First Origin", SelectorKind::Face, 1, Some(1)),
            selector(
                "origin_two",
                "Second Origin",
                SelectorKind::Face,
                1,
                Some(1),
            ),
            quantity("gap", "Gap", Dimension::Length, "0 mm"),
        ],
    )]
}

fn pattern_sections() -> Vec<PanelSection> {
    vec![section(
        "pattern",
        "Pattern",
        vec![
            // The API takes one seed for a pattern.
            selector("components", "Component", SelectorKind::Body, 1, Some(1)),
            choice(
                "mode",
                "Mode",
                &["Associative", "Rectangular", "Circular"],
                "Rectangular",
            ),
            quantity("count", "Count", Dimension::Unitless, "2"),
            quantity("spacing", "Spacing", Dimension::Length, "25 mm"),
        ],
    )]
}

fn mirror_sections() -> Vec<PanelSection> {
    vec![section(
        "mirror",
        "Mirror Components",
        vec![
            selector("components", "Components", SelectorKind::Body, 1, None),
            selector(
                "mirror_plane",
                "Mirror Plane",
                SelectorKind::WorkPlane,
                1,
                Some(1),
            ),
            toggle("opposite_hand", "Make Opposite-Hand Parts", false),
        ],
    )]
}

fn copy_sections() -> Vec<PanelSection> {
    vec![section(
        "copy",
        "Copy Components",
        vec![
            selector("components", "Components", SelectorKind::Body, 1, None),
            text_input("suffix", "Suffix", "_CPY", false),
            toggle("copy_relationships", "Copy Relationships", true),
        ],
    )]
}

fn bom_sections() -> Vec<PanelSection> {
    vec![section(
        "bom",
        "Bill of Materials",
        vec![
            choice(
                "view",
                "View",
                &["Model Data", "Structured", "Parts Only"],
                "Structured",
            ),
            toggle("enable_structured", "Enable Structured View", true),
            toggle("enable_parts_only", "Enable Parts Only View", false),
        ],
    )]
}

fn free_move_sections() -> Vec<PanelSection> {
    vec![section(
        "free_move",
        "Free Move",
        vec![
            selector("occurrence", "Component", SelectorKind::Body, 1, Some(1)),
            quantity("dx", "Delta X", Dimension::Length, "0 mm"),
            quantity("dy", "Delta Y", Dimension::Length, "0 mm"),
            quantity("dz", "Delta Z", Dimension::Length, "0 mm"),
        ],
    )]
}

fn free_rotate_sections() -> Vec<PanelSection> {
    vec![section(
        "free_rotate",
        "Free Rotate",
        vec![
            selector("occurrence", "Component", SelectorKind::Body, 1, Some(1)),
            quantity("angle", "Angle", Dimension::Angle, "0 deg"),
        ],
    )]
}

fn replace_sections() -> Vec<PanelSection> {
    vec![section(
        "replace",
        "Replace Component",
        vec![
            selector(
                "occurrence",
                "Target Component",
                SelectorKind::Body,
                1,
                Some(1),
            ),
            text_input("replacement", "Replacement File", "", true),
            toggle("replace_all", "Replace All Instances", false),
        ],
    )]
}

fn shrinkwrap_sections() -> Vec<PanelSection> {
    vec![section(
        "shrinkwrap",
        "Shrinkwrap",
        vec![
            choice(
                "style",
                "Style",
                &["Single Solid Body", "Maintain Each Solid"],
                "Single Solid Body",
            ),
            quantity(
                "min_volume",
                "Remove Parts Smaller Than",
                Dimension::Length,
                "0 mm",
            ),
            toggle("fill_voids", "Fill Internal Voids", true),
        ],
    )]
}

fn in_place_edit_sections() -> Vec<PanelSection> {
    vec![section(
        "in_place_edit",
        "In-Place Edit",
        vec![
            text_input("component_name", "New Component Name", "Part1", true),
            choice(
                "bom_structure",
                "Default BOM Structure",
                &["Normal", "Phantom", "Reference", "Purchased", "Inseparable"],
                "Normal",
            ),
            toggle("virtual_component", "Virtual Component", false),
            toggle(
                "constrain_to_plane",
                "Constrain Sketch Plane to Selected Face",
                true,
            ),
        ],
    )]
}

fn simplify_sections() -> Vec<PanelSection> {
    let presets = &["Simple", "Moderate", "Detailed", "Custom"];
    let envelopes = &["None", "All in One Envelope", "Each Top Level", "Each Part"];
    vec![section(
        "simplify",
        "Simplify Assembly",
        vec![
            choice("preset", "Preset", presets, "Moderate"),
            choice("envelopes", "Replace with Envelopes", envelopes, "None"),
            toggle("remove_holes", "Remove Holes", false),
            toggle("remove_fillets", "Remove Fillets", false),
            toggle("remove_chamfers", "Remove Chamfers", false),
        ],
    )]
}

fn express_mode_sections() -> Vec<PanelSection> {
    vec![section(
        "express_mode",
        "Express Mode",
        vec![
            toggle("enable_express", "Enable Express Mode Workflows", true),
            quantity(
                "file_threshold",
                "Unique File Threshold",
                Dimension::Unitless,
                "500",
            ),
            toggle("load_full", "Load Full Assembly", false),
        ],
    )]
}

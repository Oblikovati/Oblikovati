// SPDX-License-Identifier: GPL-2.0-only
//! The pages of the Constraint Settings panel (#4430): General, Inference, and Relax Mode.

use super::sketch_options_panel::{
    DOCUMENT_SWITCHES, OVER_CONSTRAINED, Switch, over_constrained_behavior,
    over_constrained_choice, section, set_switch, switches,
};
use oblikovati_api::types::*;
use oblikovati_command_core::{
    PanelControlSpec, PanelSection, PropertyPanelSpec, SketchApplicationOptions,
};

const INFER: &str = "infer_constraints";
const PERSIST: &str = "persist_constraints";
const EDIT_NEW: &str = "edit_when_created";
const TYPED: &str = "create_dimensions";
const PRIORITY: &str = "constraint_priority";
const RELAX: &str = "relax_mode";
const KEEP_EQUATIONS: &str = "keep_equations";
const INFER_ALL: &str = "infer_select_all";
const INFER_NONE: &str = "infer_clear_all";
const RELAX_ALL: &str = "relax_select_all";
const RELAX_NONE: &str = "relax_clear_all";

/// The identity and the label of a check box, and its bit in the settings.
type TypeBit = (&'static str, &'static str, u32);

const INFERENCE_TYPES: [TypeBit; 9] = [
    ("infer_horizontal", "Horizontal", SKETCH_INFER_HORIZONTAL.0),
    ("infer_vertical", "Vertical", SKETCH_INFER_VERTICAL.0),
    ("infer_parallel", "Parallel", SKETCH_INFER_PARALLEL.0),
    (
        "infer_perpendicular",
        "Perpendicular",
        SKETCH_INFER_PERPENDICULAR.0,
    ),
    (
        "infer_intersection",
        "Intersection",
        SKETCH_INFER_INTERSECTION.0,
    ),
    ("infer_midpoint", "Midpoint", SKETCH_INFER_MIDPOINT.0),
    ("infer_on_curve", "On Curve", SKETCH_INFER_ON_CURVE.0),
    ("infer_tangent", "Tangent", SKETCH_INFER_TANGENT.0),
    ("infer_coincident", "Coincident", SKETCH_INFER_COINCIDENT.0),
];

const RELAX_TYPES: [TypeBit; 12] = [
    ("relax_coincident", "Coincident", SKETCH_RELAX_COINCIDENT.0),
    ("relax_collinear", "Collinear", SKETCH_RELAX_COLLINEAR.0),
    ("relax_concentric", "Concentric", SKETCH_RELAX_CONCENTRIC.0),
    ("relax_fix", "Fix", SKETCH_RELAX_FIX.0),
    ("relax_parallel", "Parallel", SKETCH_RELAX_PARALLEL.0),
    (
        "relax_perpendicular",
        "Perpendicular",
        SKETCH_RELAX_PERPENDICULAR.0,
    ),
    ("relax_horizontal", "Horizontal", SKETCH_RELAX_HORIZONTAL.0),
    ("relax_vertical", "Vertical", SKETCH_RELAX_VERTICAL.0),
    ("relax_tangent", "Tangent", SKETCH_RELAX_TANGENT.0),
    ("relax_smooth", "Smooth(G2)", SKETCH_RELAX_SMOOTH.0),
    ("relax_symmetric", "Symmetric", SKETCH_RELAX_SYMMETRIC.0),
    ("relax_equal", "Equal", SKETCH_RELAX_EQUAL.0),
];

/// Without a set of the user, Relax Mode keeps these relations, because they hold a shape together.
const KEPT_BY_DEFAULT: u32 = SKETCH_RELAX_COINCIDENT.0
    | SKETCH_RELAX_TANGENT.0
    | SKETCH_RELAX_SMOOTH.0
    | SKETCH_RELAX_SYMMETRIC.0;

const PRIORITIES: [(&str, ConstraintInferencePriority); 3] = [
    (
        "Parallel and Perpendicular",
        PRIORITY_PARALLEL_PERPENDICULAR,
    ),
    ("Horizontal and Vertical", PRIORITY_HORIZONTAL_VERTICAL),
    ("None", PRIORITY_NONE),
];

const RELAX_SWITCHES: [Switch<SketchSettings>; 2] = [
    (RELAX, "Enable Relax Mode", |settings| {
        &mut settings.enable_relax_mode
    }),
    (
        KEEP_EQUATIONS,
        "Preserve Dimensions With Equation",
        |settings| &mut settings.keep_dimensions_with_equation_in_relax_mode,
    ),
];

/// The options of the application and the settings of the document that this panel changes.
pub type ConstraintSettings = (SketchApplicationOptions, SketchSettings);

fn all_bits(table: &[TypeBit]) -> u32 {
    table.iter().fold(0, |bits, (_, _, bit)| bits | bit)
}

/// The check boxes of a set of types.
fn type_boxes(table: &[TypeBit], bits: u32) -> Vec<PanelControlSpec> {
    let boxes = table
        .iter()
        .map(|(id, label, bit)| toggle(id, label, bits & bit != 0));
    boxes.collect()
}

fn toggle(id: &str, label: &str, checked: bool) -> PanelControlSpec {
    PanelControlSpec::Toggle {
        id: id.into(),
        label: label.into(),
        checked,
    }
}

fn button(id: &str, label: &str, enabled: bool) -> PanelControlSpec {
    PanelControlSpec::Button {
        id: id.into(),
        label: label.into(),
        enabled,
    }
}

fn inference_bits(settings: &SketchSettings) -> u32 {
    if settings.custom_inference_types {
        settings.inference_types.0
    } else {
        all_bits(&INFERENCE_TYPES)
    }
}

fn relax_bits(settings: &SketchSettings) -> u32 {
    if settings.custom_relax_types {
        settings.relax_types.0
    } else {
        all_bits(&RELAX_TYPES) & !KEPT_BY_DEFAULT
    }
}

/// Fill the open panel with the current values.
///
/// # Example
/// ```
/// use oblikovati_command_core::{PropertyPanelSpec, default_sketch_settings};
/// use oblikovati_gui::fill_constraint_settings;
/// let mut panel = PropertyPanelSpec::new("Shell.ConstraintSettings", "Constraint Settings");
/// fill_constraint_settings(&mut panel, &(Default::default(), default_sketch_settings()));
/// assert_eq!(panel.sections[1].title, "Inference");
/// ```
pub fn fill_constraint_settings(panel: &mut PropertyPanelSpec, current: &ConstraintSettings) {
    panel.has_pages = true;
    panel.sections = constraint_settings_pages(current);
    disable_dependents(panel);
}

pub(super) fn constraint_settings_pages(
    (options, settings): &ConstraintSettings,
) -> Vec<PanelSection> {
    vec![
        section("general", "General", general_controls(options, settings)),
        section("inference", "Inference", inference_controls(settings)),
        section("relax", "Relax Mode", relax_controls(settings)),
    ]
}

fn general_controls(
    options: &SketchApplicationOptions,
    settings: &SketchSettings,
) -> Vec<PanelControlSpec> {
    let typed = options.create_dimensions_on_value_input;
    let edit = settings.edit_dimensions_when_created;
    vec![
        toggle(EDIT_NEW, "Edit Dimension When Created", edit),
        toggle(TYPED, "Create Dimensions From Typed Sizes", typed),
        over_constrained_choice(settings.over_constrained_behavior),
    ]
}

fn inference_controls(settings: &SketchSettings) -> Vec<PanelControlSpec> {
    let mut controls = switches(&DOCUMENT_SWITCHES, settings);
    controls.retain(|control| [INFER, PERSIST].contains(&control.id()));
    controls.push(priority_choice(settings.constraint_priority));
    controls.extend(type_boxes(&INFERENCE_TYPES, inference_bits(settings)));
    controls.push(button(INFER_ALL, "Select All", true));
    controls.push(button(INFER_NONE, "Clear All", true));
    controls
}

fn priority_choice(priority: ConstraintInferencePriority) -> PanelControlSpec {
    let mut choices = PRIORITIES.iter();
    let selected = choices.find(|(_, value)| *value == priority);
    PanelControlSpec::EnumChoice {
        id: PRIORITY.into(),
        label: "Constraint Inference Priority".into(),
        options: PRIORITIES.map(|(label, _)| label.into()).into(),
        selected: selected.map_or("", |(label, _)| label).into(),
        radio: true,
    }
}

fn relax_controls(settings: &SketchSettings) -> Vec<PanelControlSpec> {
    let mut controls = switches(&RELAX_SWITCHES, settings);
    let keep = controls.pop();
    controls.extend(type_boxes(&RELAX_TYPES, relax_bits(settings)));
    controls.push(button(RELAX_ALL, "Select All", true));
    controls.push(button(RELAX_NONE, "Clear All", true));
    controls.extend(keep);
    controls
}

/// The fields that have an effect only when `owner` is on.
fn dependents(owner: &str) -> Vec<&'static str> {
    let ids = |table: &[TypeBit]| table.iter().map(|(id, ..)| *id).collect::<Vec<_>>();
    if owner == INFER {
        [ids(&INFERENCE_TYPES), vec![PERSIST, INFER_ALL, INFER_NONE]].concat()
    } else {
        [
            ids(&RELAX_TYPES),
            vec![KEEP_EQUATIONS, RELAX_ALL, RELAX_NONE],
        ]
        .concat()
    }
}

fn is_checked(panel: &PropertyPanelSpec, field: &str) -> bool {
    let mut controls = panel.sections.iter().flat_map(|page| &page.controls);
    controls.any(|control| {
        matches!(control, PanelControlSpec::Toggle { id, checked: true, .. } if id == field)
    })
}

/// A dependent field keeps its state, but the user cannot change it.
fn disable_dependents(panel: &mut PropertyPanelSpec) {
    for owner in [INFER, RELAX] {
        let is_on = is_checked(panel, owner);
        for id in dependents(owner) {
            panel.set_enabled(id, is_on);
            enable_button(panel, id, is_on);
        }
    }
}

fn enable_button(panel: &mut PropertyPanelSpec, field: &str, is_on: bool) {
    for control in panel
        .sections
        .iter_mut()
        .flat_map(|page| &mut page.controls)
    {
        match control {
            PanelControlSpec::Button { id, enabled, .. } if id == field => *enabled = is_on,
            _ => {}
        }
    }
}

/// Complete a change of the user: a bulk button changes its check boxes, and the switches of a
/// page enable the fields that depend on them.
///
/// # Example
/// ```
/// use oblikovati_command_core::{PropertyPanelSpec, default_sketch_settings};
/// use oblikovati_gui::{fill_constraint_settings, follow_constraint_settings_edit};
/// let mut panel = PropertyPanelSpec::new("Shell.ConstraintSettings", "Constraint Settings");
/// fill_constraint_settings(&mut panel, &(Default::default(), default_sketch_settings()));
/// follow_constraint_settings_edit(&mut panel, "infer_clear_all");
/// ```
pub fn follow_constraint_settings_edit(panel: &mut PropertyPanelSpec, field: &str) {
    match field {
        INFER_ALL | INFER_NONE => check_all(panel, &INFERENCE_TYPES, field == INFER_ALL),
        RELAX_ALL | RELAX_NONE => check_all(panel, &RELAX_TYPES, field == RELAX_ALL),
        _ => {}
    }
    disable_dependents(panel);
}

fn check_all(panel: &mut PropertyPanelSpec, table: &[TypeBit], is_on: bool) {
    for control in panel
        .sections
        .iter_mut()
        .flat_map(|page| &mut page.controls)
    {
        if let PanelControlSpec::Toggle { id, checked, .. } = control
            && table.iter().any(|(row, ..)| row == id)
        {
            *checked = is_on;
        }
    }
}

/// The settings after the edits of the user. Without inference there is nothing to persist.
///
/// # Example
/// ```
/// use oblikovati_command_core::{PropertyPanelSpec, default_sketch_settings};
/// use oblikovati_gui::{fill_constraint_settings, read_constraint_settings};
/// let current = (Default::default(), default_sketch_settings());
/// let mut panel = PropertyPanelSpec::new("Shell.ConstraintSettings", "Constraint Settings");
/// fill_constraint_settings(&mut panel, &current);
/// assert_eq!(read_constraint_settings(&panel, current.clone()), Ok(current));
/// ```
pub fn read_constraint_settings(
    panel: &PropertyPanelSpec,
    (mut options, mut settings): ConstraintSettings,
) -> Result<ConstraintSettings, String> {
    options.create_dimensions_on_value_input = is_checked(panel, TYPED);
    for control in panel.sections.iter().flat_map(|page| &page.controls) {
        read_control(control, &mut settings)?;
    }
    settings.persist_inferred_constraints &= settings.infer_constraints;
    read_types(panel, &mut settings);
    Ok((options, settings))
}

fn read_control(control: &PanelControlSpec, settings: &mut SketchSettings) -> Result<(), String> {
    match control {
        PanelControlSpec::Toggle { id, checked, .. } => {
            set_switch(&DOCUMENT_SWITCHES, settings, id, *checked);
            set_switch(&RELAX_SWITCHES, settings, id, *checked);
        }
        PanelControlSpec::EnumChoice { id, selected, .. } if id == OVER_CONSTRAINED => {
            settings.over_constrained_behavior = over_constrained_behavior(selected)?;
        }
        PanelControlSpec::EnumChoice { id, selected, .. } if id == PRIORITY => {
            settings.constraint_priority = read_priority(selected)?;
        }
        _ => {}
    }
    Ok(())
}

/// A set that the user did not change stays the default set.
fn read_types(panel: &PropertyPanelSpec, settings: &mut SketchSettings) {
    let checked = |table: &[TypeBit]| {
        let on = table.iter().filter(|(id, ..)| is_checked(panel, id));
        on.fold(0, |bits, (_, _, bit)| bits | bit)
    };
    let (inferred, relaxed) = (checked(&INFERENCE_TYPES), checked(&RELAX_TYPES));
    if inferred != inference_bits(settings) {
        settings.custom_inference_types = true;
        settings.inference_types = SketchInferenceTypes(inferred);
    }
    if relaxed != relax_bits(settings) {
        settings.custom_relax_types = true;
        settings.relax_types = SketchRelaxTypes(relaxed);
    }
}

fn read_priority(label: &str) -> Result<ConstraintInferencePriority, String> {
    let mut choices = PRIORITIES.iter();
    let chosen = choices.find(|(choice, _)| *choice == label);
    chosen.map(|(_, priority)| *priority).ok_or_else(|| {
        let labels = PRIORITIES.map(|(label, _)| label);
        format!("constraint inference priority {label:?}: expected one of {labels:?}")
    })
}

// SPDX-License-Identifier: GPL-2.0-only
//! The controls of the Sketch Options panel (#4308).
//!
//! The panel has only the options that change the behaviour of this application. The API keeps the
//! other options for the add-ins that read them.

use super::snap_spacing::{
    LengthFormat, read_snap_spacing, snap_spacing_controls, snap_spacing_texts,
};
use oblikovati_api::{
    types::{
        OVER_CONSTRAINED_APPLY_DRIVEN, OVER_CONSTRAINED_APPLY_DRIVING, OVER_CONSTRAINED_PROMPT,
        OverConstrainedDimensionBehavior, SketchSettings,
    },
    wire::DocumentUnitsInfo,
};
use oblikovati_command_core::{
    PanelControlSpec, PanelSection, PropertyPanelSpec, SketchApplicationOptions,
};

pub(super) type Switch<Settings> = (&'static str, &'static str, fn(&mut Settings) -> &mut bool);

/// The identity and the label of a number field, and the setting that it edits.
type CountField = (
    &'static str,
    &'static str,
    fn(&mut SketchSettings) -> &mut i64,
);

const APPLICATION_SWITCHES: [Switch<SketchApplicationOptions>; 8] = [
    ("grid_visible", "Show Grid", |options| {
        &mut options.grid_visible
    }),
    ("minor_grid_visible", "Show Minor Grid Lines", |options| {
        &mut options.minor_grid_visible
    }),
    ("axes_visible", "Show Axes", |options| {
        &mut options.axes_visible
    }),
    ("snap_to_points", "Snap to Points", |options| {
        &mut options.snap_to_points
    }),
    ("snap_to_grid", "Snap to Grid", |options| {
        &mut options.snap_to_grid
    }),
    (
        "create_dimensions",
        "Create Dimensions From Typed Sizes",
        |options| &mut options.create_dimensions_on_value_input,
    ),
    (
        "auto_scale_on_initial_dimension",
        "Auto scale sketch geometries on initial dimension",
        |options| &mut options.auto_scale_on_initial_dimension,
    ),
    (
        "constraints_of_selection",
        "Show Constraints of Selected Objects",
        |options| &mut options.show_constraints_for_selected_objects,
    ),
];

pub(super) const DOCUMENT_SWITCHES: [Switch<SketchSettings>; 4] = [
    (
        "edit_when_created",
        "Edit Dimension When Created",
        |settings| &mut settings.edit_dimensions_when_created,
    ),
    ("infer_constraints", "Infer Constraints", |settings| {
        &mut settings.infer_constraints
    }),
    ("persist_constraints", "Persist Constraints", |settings| {
        &mut settings.persist_inferred_constraints
    }),
    (
        "constraints_on_creation",
        "Display Constraints on Creation",
        |settings| &mut settings.display_constraints_on_creation,
    ),
];

const COUNTS: [CountField; 2] = [
    ("snaps_per_minor", "Snaps per Minor Line", |settings| {
        &mut settings.snaps_per_minor_grid
    }),
    (
        "minor_per_major",
        "Minor Lines per Major Line",
        |settings| &mut settings.minor_lines_per_major_grid_line,
    ),
];

pub(super) const OVER_CONSTRAINED: &str = "over_constrained";
const OVER_CONSTRAINED_CHOICES: [(&str, OverConstrainedDimensionBehavior); 3] = [
    ("Warn", OVER_CONSTRAINED_PROMPT),
    ("Apply as Driven", OVER_CONSTRAINED_APPLY_DRIVEN),
    ("Apply as Driving", OVER_CONSTRAINED_APPLY_DRIVING),
];

/// The sketch settings of a document, and the units that its lengths have on the screen.
pub type DocumentSketchOptions = (SketchSettings, DocumentUnitsInfo);

/// Fill the open panel with the current values. A document without sketches has no `document`
/// settings.
///
/// # Example
/// ```
/// use oblikovati_command_core::{PropertyPanelSpec, SketchApplicationOptions};
/// use oblikovati_gui::fill_sketch_options;
/// let mut panel = PropertyPanelSpec::new("Shell.SketchOptions", "Sketch Options");
/// fill_sketch_options(&mut panel, &SketchApplicationOptions::default(), None);
/// assert_eq!(panel.sections.len(), 1);
/// ```
pub fn fill_sketch_options(
    panel: &mut PropertyPanelSpec,
    options: &SketchApplicationOptions,
    document: Option<&DocumentSketchOptions>,
) {
    panel.sections = sketch_options_sections(options, document);
    // This panel has no field for the unit, thus these texts tell the unit of the document.
    panel.live_values = snap_spacing_texts(&panel.sections);
}

/// The sections of the panel with the current values. A document without sketches has no
/// `document` settings.
///
/// # Example
/// ```
/// use oblikovati_command_core::SketchApplicationOptions;
/// use oblikovati_gui::sketch_options_sections;
/// let options = SketchApplicationOptions::default();
/// assert_eq!(sketch_options_sections(&options, None).len(), 1);
/// ```
pub fn sketch_options_sections(
    options: &SketchApplicationOptions,
    document: Option<&DocumentSketchOptions>,
) -> Vec<PanelSection> {
    let controls = switches(&APPLICATION_SWITCHES, options);
    let application = section("sketch_application", "Sketch", controls);
    let document = document.map(|(settings, units)| {
        let controls = document_sketch_controls(settings, &LengthFormat::of(units));
        section("sketch_document", "Active Document", controls)
    });
    std::iter::once(application).chain(document).collect()
}

/// The button of the Sketch page that opens the Constraint Settings.
pub const CONSTRAINT_SETTINGS_BUTTON: &str = "constraint_settings";

/// The Sketch page of the Application Options.
///
/// # Example
/// ```
/// let page = oblikovati_gui::sketch_options_page(&Default::default());
/// assert_eq!(page.title, "Sketch");
/// ```
pub fn sketch_options_page(options: &SketchApplicationOptions) -> PanelSection {
    let mut controls = switches(&APPLICATION_SWITCHES, options);
    controls.push(PanelControlSpec::Button {
        id: CONSTRAINT_SETTINGS_BUTTON.into(),
        label: "Constraint Settings".into(),
        enabled: true,
    });
    section("sketch_application", "Sketch", controls)
}

/// The sketch settings that the document keeps in its file.
/// It always has the grid steps, thus the panel does not show the steps of the application.
pub(super) fn document_sketch_controls(
    settings: &SketchSettings,
    lengths: &LengthFormat,
) -> Vec<PanelControlSpec> {
    let mut controls = vec![over_constrained_choice(settings.over_constrained_behavior)];
    controls.extend(switches(&DOCUMENT_SWITCHES, settings));
    controls.extend(snap_spacing_controls(settings, lengths));
    controls.extend(counts(settings));
    controls
}

/// Take the value of one control; a control of a different setting changes nothing.
pub(super) fn read_document_sketch_control(
    control: &PanelControlSpec,
    settings: &mut SketchSettings,
    lengths: &LengthFormat,
) -> Result<(), String> {
    match control {
        PanelControlSpec::Toggle { id, checked, .. } => {
            set_switch(&DOCUMENT_SWITCHES, settings, id, *checked);
        }
        PanelControlSpec::TextInput { id, value, .. } => read_count(settings, id, value)?,
        PanelControlSpec::QuantityInput { id, expression, .. } => {
            read_snap_spacing(settings, (id, expression), lengths)?;
        }
        PanelControlSpec::EnumChoice { id, selected, .. } if id == OVER_CONSTRAINED => {
            settings.over_constrained_behavior = over_constrained_behavior(selected)?;
        }
        _ => {}
    }
    Ok(())
}

/// The options after the edits of the user in `panel`. An option without a control keeps its value.
///
/// # Example
/// ```
/// use oblikovati_command_core::{PropertyPanelSpec, SketchApplicationOptions};
/// use oblikovati_gui::{read_sketch_options, sketch_options_sections};
/// let options = SketchApplicationOptions::default();
/// let mut panel = PropertyPanelSpec::new("Shell.SketchOptions", "Sketch Options");
/// panel.sections = sketch_options_sections(&options, None);
/// assert_eq!(read_sketch_options(&panel, (options.clone(), None)), Ok((options, None)));
/// ```
pub fn read_sketch_options(
    panel: &PropertyPanelSpec,
    (mut options, mut document): (SketchApplicationOptions, Option<DocumentSketchOptions>),
) -> Result<(SketchApplicationOptions, Option<SketchSettings>), String> {
    for control in panel.sections.iter().flat_map(|section| &section.controls) {
        if let PanelControlSpec::Toggle { id, checked, .. } = control {
            set_switch(&APPLICATION_SWITCHES, &mut options, id, *checked);
        }
        if let Some((settings, units)) = document.as_mut() {
            read_document_sketch_control(control, settings, &LengthFormat::of(units))?;
        }
    }
    options.validate()?;
    Ok((options, document.map(|(settings, _)| settings)))
}

pub(super) fn switches<Settings: Clone>(
    table: &[Switch<Settings>],
    settings: &Settings,
) -> Vec<PanelControlSpec> {
    let mut settings = settings.clone();
    let rows = table.iter().map(|(id, label, value)| {
        let checked = *value(&mut settings);
        PanelControlSpec::Toggle {
            id: (*id).into(),
            label: (*label).into(),
            checked,
        }
    });
    rows.collect()
}

pub(super) fn set_switch<Settings>(
    table: &[Switch<Settings>],
    settings: &mut Settings,
    id: &str,
    checked: bool,
) {
    let mut rows = table.iter();
    if let Some((_, _, value)) = rows.find(|(row, ..)| *row == id) {
        *value(settings) = checked;
    }
}

fn counts(settings: &SketchSettings) -> Vec<PanelControlSpec> {
    let mut settings = settings.clone();
    let rows = COUNTS.iter();
    rows.map(|(id, label, value)| PanelControlSpec::TextInput {
        id: (*id).into(),
        label: (*label).into(),
        value: value(&mut settings).to_string(),
        required: true,
    })
    .collect()
}

fn read_count(settings: &mut SketchSettings, id: &str, text: &str) -> Result<(), String> {
    if let Some((_, label, value)) = COUNTS.iter().find(|(row, ..)| *row == id) {
        let count = text.trim().parse().ok().filter(|count: &i64| *count >= 1);
        *value(settings) =
            count.ok_or_else(|| format!("{label} {text:?}: expected a whole number from 1"))?;
    }
    Ok(())
}

pub(super) fn over_constrained_choice(
    behavior: OverConstrainedDimensionBehavior,
) -> PanelControlSpec {
    let mut choices = OVER_CONSTRAINED_CHOICES.iter();
    let selected = choices.find(|(_, choice)| *choice == behavior);
    let labels = OVER_CONSTRAINED_CHOICES.iter();
    PanelControlSpec::EnumChoice {
        id: OVER_CONSTRAINED.into(),
        label: "Over-Constrained Dimension".into(),
        options: labels.map(|(label, _)| (*label).into()).collect(),
        selected: selected.map_or("", |(label, _)| label).into(),
        radio: false,
    }
}

pub(super) fn over_constrained_behavior(
    label: &str,
) -> Result<OverConstrainedDimensionBehavior, String> {
    let mut choices = OVER_CONSTRAINED_CHOICES.iter();
    let chosen = choices.find(|(choice, _)| *choice == label);
    chosen.map(|(_, behavior)| *behavior).ok_or_else(|| {
        let labels = OVER_CONSTRAINED_CHOICES.map(|(label, _)| label);
        format!("over-constrained dimension {label:?}: expected one of {labels:?}")
    })
}

pub(super) fn section(id: &str, title: &str, controls: Vec<PanelControlSpec>) -> PanelSection {
    PanelSection {
        id: id.into(),
        title: title.into(),
        collapsed: false,
        controls,
    }
}

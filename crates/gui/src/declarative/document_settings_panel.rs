// SPDX-License-Identifier: GPL-2.0-only
//! The pages of the Document Settings panel (#4429).
//!
//! Each control is a setting that the document has. A page without such a setting says so.

use super::sketch_options_panel::{
    Switch, document_sketch_controls, read_document_sketch_control, section, set_switch, switches,
};
use oblikovati_api::{
    types::{
        DEFAULT_DISPLAY_MODE_SOURCE, DisplayModeEnum, ORTHOGRAPHIC_PROJECTION,
        OVERRIDE_DISPLAY_MODE_SOURCE, PERSPECTIVE_PROJECTION, SketchSettings,
    },
    wire::{DisplaySettingsView, DocumentUnitsInfo, ParameterSettingsInfo},
};
use oblikovati_command_core::{PanelControlSpec, PanelSection, PropertyPanelSpec};

const OWN_DISPLAY: &str = "own_display";
const DISPLAY_MODE: &str = "display_mode";
const PROJECTION: &str = "projection";
const LENGTH: &str = "length_unit";
const ANGLE: &str = "angle_unit";
const RECOMPUTE: &str = "auto_recompute";
const DEFER: &str = "defer_updates";
const LINEAR: &str = "linear_tolerance";
const ANGULAR: &str = "angular_tolerance";
const ORTHOGRAPHIC: &str = "Orthographic";
const PERSPECTIVE: &str = "Perspective";

/// The identity and the label of a count of decimal places, and the setting that it edits.
type Precision<Settings> = (&'static str, &'static str, fn(&mut Settings) -> &mut i64);

const UNIT_PRECISIONS: [Precision<DocumentUnitsInfo>; 2] = [
    ("length_precision", "Length Decimal Places", |units| {
        &mut units.length_display_precision
    }),
    ("angle_precision", "Angle Decimal Places", |units| {
        &mut units.angle_display_precision
    }),
];

const TOLERANCE_PRECISIONS: [Precision<ParameterSettingsInfo>; 2] = [
    ("linear_places", "Linear Dimension Places", |settings| {
        &mut settings.linear_dimension_precision
    }),
    ("angular_places", "Angular Dimension Places", |settings| {
        &mut settings.angular_dimension_precision
    }),
];

const TOLERANCE_SWITCHES: [Switch<ParameterSettingsInfo>; 2] = [
    (
        "use_standard_tolerances",
        "Use Standard Tolerancing Values",
        |settings| &mut settings.use_standard_tolerances,
    ),
    (
        "export_standard_tolerances",
        "Export Standard Tolerance Values",
        |settings| &mut settings.export_standard_tolerances,
    ),
];

/// The settings of one document, as the API gives them.
///
/// # Example
/// ```
/// let settings = oblikovati_gui::GuiDocumentSettings::default();
/// assert!(settings.sketch.is_none());
/// ```
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GuiDocumentSettings {
    pub display: DisplaySettingsView,
    /// The display modes that a window can have, with their names.
    pub display_modes: Vec<(String, DisplayModeEnum)>,
    pub units: DocumentUnitsInfo,
    /// Only a document with sketches has these settings.
    pub sketch: Option<SketchSettings>,
    pub recompute: bool,
    /// Only a drawing can hold the updates of its views.
    pub defer_updates: Option<bool>,
    /// Only a document with parameters has these settings.
    pub tolerances: Option<ParameterSettingsInfo>,
}

/// The six pages of the panel with the current values.
///
/// # Example
/// ```
/// use oblikovati_gui::{GuiDocumentSettings, document_settings_pages};
/// let pages = document_settings_pages(&GuiDocumentSettings::default());
/// assert_eq!(pages[0].title, "Standard");
/// ```
pub fn document_settings_pages(settings: &GuiDocumentSettings) -> Vec<PanelSection> {
    let sketch = settings.sketch.as_ref().map(document_sketch_controls);
    let tolerance = settings.tolerances.as_ref().map(tolerance_controls);
    let recompute = PanelControlSpec::Toggle {
        id: RECOMPUTE.into(),
        label: "Auto Recompute Downstream".into(),
        checked: settings.recompute,
    };
    vec![
        section("standard", "Standard", standard_controls(settings)),
        section("units", "Units", unit_controls(&settings.units)),
        section("sketch", "Sketch", or_note(sketch, "sketch")),
        section("modeling", "Modeling", vec![recompute]),
        section(
            "bill",
            "Bill of Materials",
            or_note(None, "bill of materials"),
        ),
        section(
            "tolerance",
            "Default Tolerance",
            or_note(tolerance, "tolerance"),
        ),
    ]
}

/// The settings after the edits of the user; a setting without a control keeps its value.
///
/// # Example
/// ```
/// use oblikovati_command_core::PropertyPanelSpec;
/// use oblikovati_gui::{GuiDocumentSettings, document_settings_pages, read_document_settings};
/// let settings = GuiDocumentSettings::default();
/// let mut panel = PropertyPanelSpec::new("Shell.DocumentSettings", "Document Settings");
/// panel.sections = document_settings_pages(&settings);
/// let read = read_document_settings(&panel, settings.clone()).unwrap();
/// assert_eq!(read.units, settings.units);
/// ```
pub fn read_document_settings(
    panel: &PropertyPanelSpec,
    mut settings: GuiDocumentSettings,
) -> Result<GuiDocumentSettings, String> {
    for control in panel.sections.iter().flat_map(|page| &page.controls) {
        read_control(control, &mut settings)?;
        if let Some(sketch) = settings.sketch.as_mut() {
            read_document_sketch_control(control, sketch)?;
        }
    }
    Ok(settings)
}

fn standard_controls(settings: &GuiDocumentSettings) -> Vec<PanelControlSpec> {
    let has_own = settings.display.display_mode_source == OVERRIDE_DISPLAY_MODE_SOURCE;
    let own = toggle(OWN_DISPLAY, "Own Display Settings for New Windows", has_own);
    let defer = settings.defer_updates;
    std::iter::once(own)
        .chain(display_mode(settings))
        .chain([projection(settings)])
        .chain(defer.map(|checked| toggle(DEFER, "Defer Updates", checked)))
        .collect()
}

fn toggle(id: &str, label: &str, checked: bool) -> PanelControlSpec {
    PanelControlSpec::Toggle {
        id: id.into(),
        label: label.into(),
        checked,
    }
}

fn display_mode(settings: &GuiDocumentSettings) -> Option<PanelControlSpec> {
    let chosen = settings.display.new_window_display_mode;
    let modes = &settings.display_modes;
    let (name, _) = modes.iter().find(|(_, mode)| *mode == chosen)?;
    let names = modes.iter().map(|(name, _)| name.as_str()).collect();
    Some(choice(DISPLAY_MODE, "Display Mode", names, name))
}

fn projection(settings: &GuiDocumentSettings) -> PanelControlSpec {
    let is_parallel = settings.display.new_window_projection == ORTHOGRAPHIC_PROJECTION;
    let selected = if is_parallel {
        ORTHOGRAPHIC
    } else {
        PERSPECTIVE
    };
    let names = vec![ORTHOGRAPHIC, PERSPECTIVE];
    choice(PROJECTION, "Projection", names, selected)
}

fn unit_controls(units: &DocumentUnitsInfo) -> Vec<PanelControlSpec> {
    let mut controls = vec![
        unit_choice(
            LENGTH,
            "Length Unit",
            &["mm", "cm", "m", "in"],
            &units.length_unit,
        ),
        unit_choice(ANGLE, "Angle Unit", &["deg", "rad"], &units.angle_unit),
    ];
    controls.extend(precisions(&UNIT_PRECISIONS, units));
    controls
}

fn tolerance_controls(settings: &ParameterSettingsInfo) -> Vec<PanelControlSpec> {
    let mut controls = switches(&TOLERANCE_SWITCHES, settings);
    let (linear, angular) = (
        &settings.linear_standard_tolerance,
        &settings.angular_standard_tolerance,
    );
    controls.push(text(LINEAR, "Linear Tolerance", linear, false));
    controls.push(text(ANGULAR, "Angular Tolerance", angular, false));
    controls.extend(precisions(&TOLERANCE_PRECISIONS, settings));
    controls
}

fn or_note(controls: Option<Vec<PanelControlSpec>>, page: &str) -> Vec<PanelControlSpec> {
    controls.unwrap_or_else(|| {
        let text = format!("This document has no {page} settings.");
        let id = format!("no {page}");
        vec![PanelControlSpec::Note { id, text }]
    })
}

/// A document can have a unit that the list does not have, such as feet.
fn unit_choice(id: &str, label: &str, units: &[&str], unit: &str) -> PanelControlSpec {
    let mut options = units.to_vec();
    if !options.contains(&unit) {
        options.push(unit);
    }
    choice(id, label, options, unit)
}

fn choice(id: &str, label: &str, options: Vec<&str>, selected: &str) -> PanelControlSpec {
    PanelControlSpec::EnumChoice {
        id: id.into(),
        label: label.into(),
        options: options.into_iter().map(Into::into).collect(),
        selected: selected.into(),
        radio: false,
    }
}

fn text(id: &str, label: &str, value: &str, required: bool) -> PanelControlSpec {
    PanelControlSpec::TextInput {
        id: id.into(),
        label: label.into(),
        value: value.into(),
        required,
    }
}

fn precisions<Settings: Clone>(
    table: &[Precision<Settings>],
    settings: &Settings,
) -> Vec<PanelControlSpec> {
    let mut settings = settings.clone();
    let rows = table.iter();
    rows.map(|(id, label, value)| text(id, label, &value(&mut settings).to_string(), true))
        .collect()
}

fn read_precision<Settings>(
    table: &[Precision<Settings>],
    settings: &mut Settings,
    (id, typed): (&str, &str),
) -> Result<(), String> {
    let Some((_, label, value)) = table.iter().find(|(row, ..)| *row == id) else {
        return Ok(());
    };
    let places = typed.trim().parse().ok().filter(|it: &i64| *it >= 0);
    *value(settings) =
        places.ok_or_else(|| format!("{label} {typed:?}: expected a whole number from 0"))?;
    Ok(())
}

fn read_control(
    control: &PanelControlSpec,
    settings: &mut GuiDocumentSettings,
) -> Result<(), String> {
    match control {
        PanelControlSpec::Toggle { id, checked, .. } => read_toggle(id, *checked, settings),
        PanelControlSpec::EnumChoice { id, selected, .. } => read_choice(id, selected, settings),
        PanelControlSpec::TextInput { id, value, .. } => return read_text(id, value, settings),
        _ => {}
    }
    Ok(())
}

fn read_toggle(id: &str, checked: bool, settings: &mut GuiDocumentSettings) {
    match id {
        RECOMPUTE => settings.recompute = checked,
        DEFER => settings.defer_updates = Some(checked),
        OWN_DISPLAY if checked => {
            settings.display.display_mode_source = OVERRIDE_DISPLAY_MODE_SOURCE;
        }
        OWN_DISPLAY => settings.display.display_mode_source = DEFAULT_DISPLAY_MODE_SOURCE,
        _ => {
            if let Some(tolerances) = settings.tolerances.as_mut() {
                set_switch(&TOLERANCE_SWITCHES, tolerances, id, checked);
            }
        }
    }
}

fn read_choice(id: &str, selected: &str, settings: &mut GuiDocumentSettings) {
    match id {
        LENGTH => selected.clone_into(&mut settings.units.length_unit),
        ANGLE => selected.clone_into(&mut settings.units.angle_unit),
        PROJECTION => {
            let is_parallel = selected == ORTHOGRAPHIC;
            settings.display.new_window_projection = if is_parallel {
                ORTHOGRAPHIC_PROJECTION
            } else {
                PERSPECTIVE_PROJECTION
            };
        }
        DISPLAY_MODE => {
            let mut modes = settings.display_modes.iter();
            if let Some((_, mode)) = modes.find(|(name, _)| *name == selected) {
                settings.display.new_window_display_mode = *mode;
            }
        }
        _ => {}
    }
}

fn read_text(id: &str, typed: &str, settings: &mut GuiDocumentSettings) -> Result<(), String> {
    read_precision(&UNIT_PRECISIONS, &mut settings.units, (id, typed))?;
    let Some(tolerances) = settings.tolerances.as_mut() else {
        return Ok(());
    };
    match id {
        LINEAR => typed
            .trim()
            .clone_into(&mut tolerances.linear_standard_tolerance),
        ANGULAR => typed
            .trim()
            .clone_into(&mut tolerances.angular_standard_tolerance),
        _ => read_precision(&TOLERANCE_PRECISIONS, tolerances, (id, typed))?,
    }
    Ok(())
}

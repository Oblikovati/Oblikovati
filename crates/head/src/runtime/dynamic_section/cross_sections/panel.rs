// SPDX-License-Identifier: GPL-2.0-only
//! The window of the Cross Section Editor: the fields of a group, and what an edit changes (#4405).

use super::{
    COMMAND, TITLE,
    group::{AXES, AxisSections, RadialSections, SectionGroup},
};
use oblikovati_command_core::{
    PanelControlSpec as Control, PanelSection, PanelValue, PropertyPanelSpec, SelectorKind,
};
use oblikovati_foundation::Dimension;

pub(super) const GROUP: &str = "Group";
pub(super) const LIVE: &str = "Live Apply";
pub(super) const ALL_OBJECTS: &str = "All Objects";
pub(super) const PLANES: &str = "Planes";
pub(super) const NEW: &str = "New Group";
pub(super) const DELETE: &str = "Delete Group";
pub(super) const CLEAR: &str = "Clear";
pub(super) const PROMOTE: &str = "Promote";
const NAME: &str = "Name";
const PICKED: &str = "Picked Planes";
const RADIAL: &str = "Radial Planes";
const RADIAL_AXIS: &str = "Radial Axis";
const CURVATURE: &str = "Show Curvature";
const SCALE: &str = "Curvature Scale";
const SAMPLES: &str = "Curvature Samples";

fn toggle(label: &str, checked: bool) -> Control {
    Control::Toggle {
        id: label.into(),
        label: label.into(),
        checked,
    }
}

fn button(label: &str, enabled: bool) -> Control {
    Control::Button {
        id: label.into(),
        label: label.into(),
        enabled,
    }
}

fn value(label: String, dimension: Dimension, expression: &str) -> Control {
    Control::QuantityInput {
        id: label.clone(),
        label,
        dimension,
        expression: expression.into(),
        parameter_menu: false,
    }
}

fn choice(label: &str, options: Vec<String>, selected: &str) -> Control {
    Control::EnumChoice {
        id: label.into(),
        label: label.into(),
        options,
        selected: selected.into(),
        radio: false,
    }
}

fn section(title: &str, controls: Vec<Control>) -> PanelSection {
    PanelSection {
        id: title.into(),
        title: title.into(),
        collapsed: false,
        controls,
    }
}

/// The parts of a field of an axis after the letter of the axis.
const AXIS_FIELDS: [&str; 3] = ["Step", "Start", "End"];

fn axis_controls(axis: usize, sections: &AxisSections) -> Vec<Control> {
    let axis = AXES[axis];
    let length = |field: usize, text: &str| {
        value(
            format!("{axis} {}", AXIS_FIELDS[field]),
            Dimension::Length,
            text,
        )
    };
    vec![
        toggle(&format!("{axis} Sections"), sections.enabled),
        length(0, &sections.step),
        toggle(&format!("{axis} Automatic Range"), sections.automatic),
        length(1, &sections.start),
        length(2, &sections.end),
    ]
}

fn plane_controls(group: &SectionGroup) -> Vec<Control> {
    let planes = Control::Selector {
        id: PLANES.into(),
        label: PLANES.into(),
        kind: SelectorKind::WorkPlane,
        min_count: 0,
        max_count: None,
        selected_count: group.picked.len(),
    };
    vec![toggle(PICKED, group.uses_picked), planes]
}

fn radial_controls(radial: &RadialSections) -> Vec<Control> {
    let axes = AXES.map(Into::into).into();
    let mut controls = vec![
        toggle(RADIAL, radial.enabled),
        choice(RADIAL_AXIS, axes, AXES[radial.axis.min(2)]),
    ];
    let origin = AXES.iter().zip(&radial.origin);
    let origin = origin.map(|(axis, at)| value(radial_field(axis), Dimension::Length, at));
    controls.extend(origin);
    let angles = AXIS_FIELDS
        .iter()
        .zip([&radial.step, &radial.start, &radial.end]);
    let angles = angles.map(|(field, at)| value(radial_field(field), Dimension::Angle, at));
    controls.extend(angles);
    controls
}

fn radial_field(part: &str) -> String {
    format!("Radial {part}")
}

fn curvature_controls(group: &SectionGroup) -> Vec<Control> {
    let plain = |label: &str, text: &str| value(label.into(), Dimension::Unitless, text);
    vec![
        toggle(CURVATURE, group.shows_curvature),
        plain(SCALE, &group.curvature_scale),
        plain(SAMPLES, &group.curvature_samples),
    ]
}

/// The groups of the document that the window has open.
pub(super) struct Edited<'a> {
    pub(super) groups: &'a [SectionGroup],
    pub(super) current: usize,
    pub(super) is_live: bool,
}

fn group_controls(edited: &Edited, group: &SectionGroup) -> Vec<Control> {
    let names = edited.groups.iter().map(|it| it.name.clone()).collect();
    let name = Control::TextInput {
        id: NAME.into(),
        label: NAME.into(),
        value: group.name.clone(),
        required: true,
    };
    vec![
        choice(GROUP, names, &group.name),
        name,
        button(NEW, true),
        button(DELETE, true),
        toggle(ALL_OBJECTS, group.bodies.is_empty()),
        toggle(LIVE, edited.is_live),
        button(CLEAR, true),
        button(PROMOTE, true),
    ]
}

/// The window for the current group. Without a group the user can only add one.
pub(super) fn editor_panel(edited: &Edited) -> PropertyPanelSpec {
    let mut panel = PropertyPanelSpec::new(COMMAND, TITLE);
    let Some(group) = edited.groups.get(edited.current) else {
        panel.sections = vec![section("Cross Section Group", vec![button(NEW, true)])];
        return panel;
    };
    let axes = group.axes.iter().enumerate();
    let axes = axes.flat_map(|(axis, sections)| axis_controls(axis, sections));
    panel.sections = vec![
        section("Cross Section Group", group_controls(edited, group)),
        section("Axis Aligned", axes.collect()),
        section("Work Planes", plane_controls(group)),
        section("Radial Sections", radial_controls(&group.radial)),
        section("Curvature Comb", curvature_controls(group)),
    ];
    disable_unused(&mut panel, group);
    panel
}

fn disable_unused(panel: &mut PropertyPanelSpec, group: &SectionGroup) {
    for (axis, sections) in AXES.iter().zip(&group.axes) {
        for field in ["Start", "End"] {
            panel.set_enabled(&format!("{axis} {field}"), !sections.automatic);
        }
    }
    for field in [SCALE, SAMPLES] {
        panel.set_enabled(field, group.shows_curvature);
    }
}

impl SectionGroup {
    /// Take the edit of one field; `false` for a field that no group has.
    pub(super) fn edit(&mut self, field: &str, value: &PanelValue) -> bool {
        let is_known = match value {
            PanelValue::Toggle(on) => self.toggle(field).map(|own| *own = *on),
            PanelValue::Expression(text) | PanelValue::Text(text) => {
                self.text(field).map(|own| own.clone_from(text))
            }
            PanelValue::Choice(name) if field == RADIAL_AXIS => {
                axis_of(name).map(|axis| self.radial.axis = axis)
            }
            PanelValue::Selection(items) if field == PLANES && items.is_empty() => {
                self.picked.clear();
                Some(())
            }
            _ => None,
        };
        is_known.is_some()
    }

    fn toggle(&mut self, field: &str) -> Option<&mut bool> {
        match field {
            PICKED => Some(&mut self.uses_picked),
            RADIAL => Some(&mut self.radial.enabled),
            CURVATURE => Some(&mut self.shows_curvature),
            _ => {
                let (axis, part) = field.split_once(' ')?;
                let sections = &mut self.axes[axis_of(axis)?];
                match part {
                    "Sections" => Some(&mut sections.enabled),
                    "Automatic Range" => Some(&mut sections.automatic),
                    _ => None,
                }
            }
        }
    }

    fn text(&mut self, field: &str) -> Option<&mut String> {
        match field {
            NAME => return Some(&mut self.name),
            SCALE => return Some(&mut self.curvature_scale),
            SAMPLES => return Some(&mut self.curvature_samples),
            _ => {}
        }
        let (owner, part) = field.split_once(' ')?;
        if owner == "Radial" {
            return self.radial.text(part);
        }
        let sections = &mut self.axes[axis_of(owner)?];
        match part {
            "Step" => Some(&mut sections.step),
            "Start" => Some(&mut sections.start),
            "End" => Some(&mut sections.end),
            _ => None,
        }
    }
}

fn axis_of(name: &str) -> Option<usize> {
    AXES.iter().position(|axis| *axis == name)
}

impl RadialSections {
    fn text(&mut self, part: &str) -> Option<&mut String> {
        match part {
            "Step" => Some(&mut self.step),
            "Start" => Some(&mut self.start),
            "End" => Some(&mut self.end),
            axis => Some(&mut self.origin[axis_of(axis)?]),
        }
    }
}

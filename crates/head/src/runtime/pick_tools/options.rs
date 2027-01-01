// SPDX-License-Identifier: GPL-2.0-only
//! The panel of the selection tools: one list of controls for each tool, and one place for the
//! values that the user changed (#4405).
//!
//! The panel stays open beside the picks. OK closes it, and the tool goes on with its values.

use super::{PickChange, PickTool};
use oblikovati_command_core::{PanelControlSpec, PanelSection, PanelValue, PropertyPanelSpec};
use oblikovati_foundation::{Dimension, UnitsOfMeasure};
use std::collections::BTreeMap;

pub(super) const RESET: &str = "Reset";
pub(super) const CLEAR: &str = "Clear";
pub(super) const ALL_ON: &str = "All On";
pub(super) const ALL_OFF: &str = "All Off";
pub(super) const NAME: &str = "Name";
pub(super) const LASSO: &str = "Use Lasso";
pub(super) const BOX: &str = "Box-select with click-drag";
pub(super) const ON_RELEASE: &str = "Selecting with click-release";
const LAYER_FILTER: &str = "Filter unpickable layers";
const FILTER_ENABLED: &str = "Filter Enabled";
const LEFT_BUTTON: &str = "Left Button";
pub(super) const CURVES: &str = "Curves";
pub(super) const CONSTRUCTION: &str = "Construction Objects";
pub(super) const SHELLS: &str = "Shells";
pub(super) const SURFACES: &str = "Surfaces";
pub(super) const MESHES: &str = "Meshes";
pub(super) const LIGHTS: &str = "Lights";
pub(super) const SECTIONS: &str = "Sections";
pub(super) const OTHERS: &str = "Others";
pub(super) const ON_SURFACE: &str = "Curves on Surface";
pub(super) const VISUAL: &str = "Visual";
pub(super) const GEOMETRY: &str = "Geometry";
const SURFACE_TYPES: &str = "Surface Types";
const PICK_LEVEL: &str = "Pick Level";
const CONTINUITY: &str = "Continuity";
const TANGENT: &str = "G1 Tangent";
const USUAL_TOLERANCES: &str = "Use Construction";
pub(super) const GAP: &str = "Maximum Gap G0";
pub(super) const ANGLE: &str = "Tangent Angle G1";

/// A control of a panel, with its usual value.
enum Control {
    Switch(&'static str, bool),
    /// The options of a list or of a row of radio buttons; the number tells the usual one.
    Choice(&'static str, &'static [&'static str], usize, bool),
    /// A length in centimeters or an angle in radians.
    Number(&'static str, Dimension, f64),
    Text(&'static str),
    Note(&'static str),
    Button(&'static str),
}

use Control::{Button, Choice, Note, Number, Switch, Text};

/// The controls of one group of tools.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum PanelKind {
    Objects,
    Points,
    CurvesOnSurface,
    Components,
    References,
    Chain,
}

const LASSO_PROMPT: &str =
    "Use mouse to pick/unpick. [Left] Toggle | [Middle] Add | [Right] Unpick.";

const OBJECTS: &[Control] = &[
    Text(NAME),
    Switch(BOX, true),
    Switch(ON_RELEASE, true),
    Choice(LAYER_FILTER, &["Filter Off", FILTER_ENABLED], 0, true),
    Choice(LEFT_BUTTON, &["Toggle", "Add", "Unpick"], 0, true),
    Button(RESET),
];
const POINTS: &[Control] = &[Switch(LASSO, false), Note(LASSO_PROMPT), Button(RESET)];
const CURVES_ON_SURFACE: &[Control] =
    &[Switch(VISUAL, true), Switch(GEOMETRY, true), Button(RESET)];
const COMPONENTS: &[Control] = &[
    Button(ALL_ON),
    Button(ALL_OFF),
    Switch(CURVES, true),
    Switch(CONSTRUCTION, true),
    Switch(SHELLS, true),
    Switch(SURFACES, true),
    Switch(MESHES, true),
    Switch(LIGHTS, true),
    Switch(SECTIONS, true),
    Switch(OTHERS, true),
    Choice(
        SURFACE_TYPES,
        &["Multi Span", "Single Span", "Trimmed", "All"],
        3,
        false,
    ),
    Button(RESET),
];
const REFERENCES: &[Control] = &[
    Choice(
        PICK_LEVEL,
        &["Alternative", "File", "Layer", "Object", "Component"],
        4,
        false,
    ),
    Switch(CURVES, true),
    Switch(SURFACES, true),
    Switch(SHELLS, true),
    Switch(MESHES, true),
    Button(RESET),
];
const CHAIN: &[Control] = &[
    Note("Pick initial surface or curve on surface."),
    Choice(CONTINUITY, &["G0 Position", TANGENT], 0, false),
    Switch(USUAL_TOLERANCES, false),
    // tol:class-a-g0 — 0.01 mm, and tol:class-a-g1 — 0.1 degrees, as the surface tools use them
    Number(GAP, Dimension::Length, 0.001),
    Number(ANGLE, Dimension::Angle, std::f64::consts::PI / 1800.0),
    Switch(SURFACES, true),
    Switch(CURVES, true),
    Switch(ON_SURFACE, true),
    Button(RESET),
    Button(CLEAR),
];

impl PanelKind {
    const fn controls(self) -> &'static [Control] {
        match self {
            Self::Objects => OBJECTS,
            Self::Points => POINTS,
            Self::CurvesOnSurface => CURVES_ON_SURFACE,
            Self::Components => COMPONENTS,
            Self::References => REFERENCES,
            Self::Chain => CHAIN,
        }
    }

    fn usual(self, name: &str) -> Option<PanelValue> {
        self.controls().iter().find_map(|control| match control {
            Switch(id, on) if *id == name => Some(PanelValue::Toggle(*on)),
            Choice(id, options, usual, _) if *id == name => {
                Some(PanelValue::Choice(options[*usual].into()))
            }
            _ => None,
        })
    }
}

/// How far the chain goes on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct ChainLimits {
    /// The largest gap in centimeters.
    pub(super) gap: f64,
    /// The largest angle in radians; `None` when a position is sufficient.
    pub(super) angle: Option<f64>,
}

/// The values of the open panel that are not the usual ones.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct PickOptions {
    kind: Option<PanelKind>,
    changed: BTreeMap<&'static str, PanelValue>,
    numbers: BTreeMap<&'static str, f64>,
}

impl PickOptions {
    pub(super) fn of(kind: Option<PanelKind>) -> Self {
        Self {
            kind,
            ..Self::default()
        }
    }

    fn value(&self, name: &str) -> Option<PanelValue> {
        let usual = || self.kind?.usual(name);
        self.changed.get(name).cloned().or_else(usual)
    }

    /// A switch that the panel does not have is off.
    pub(super) fn is_on(&self, name: &str) -> bool {
        self.value(name) == Some(PanelValue::Toggle(true))
    }

    fn choice(&self, name: &str) -> String {
        match self.value(name) {
            Some(PanelValue::Choice(text)) => text,
            _ => String::new(),
        }
    }

    pub(super) fn level(&self) -> String {
        self.choice(PICK_LEVEL)
    }

    pub(super) fn surface_types(&self) -> String {
        self.choice(SURFACE_TYPES)
    }

    pub(super) fn skips_locked_layers(&self) -> bool {
        self.choice(LAYER_FILTER) == FILTER_ENABLED
    }

    /// What the left button does. The other buttons have one function for all tools.
    pub(super) fn left_button(&self) -> PickChange {
        match self.choice(LEFT_BUTTON).as_str() {
            "Add" => PickChange::Add,
            "Unpick" => PickChange::Unpick,
            _ => PickChange::Toggle,
        }
    }

    /// The name that the user typed, with its wildcards.
    pub(super) fn name(&self) -> Option<&str> {
        match self.changed.get(NAME) {
            Some(PanelValue::Text(text)) => Some(text.trim()).filter(|text| !text.is_empty()),
            _ => None,
        }
    }

    pub(super) fn chain_limits(&self) -> ChainLimits {
        let is_tangent = self.choice(CONTINUITY) == TANGENT;
        ChainLimits {
            gap: self.number(GAP),
            angle: is_tangent.then(|| self.number(ANGLE)),
        }
    }

    fn number(&self, name: &str) -> f64 {
        let typed = self.numbers.get(name).copied();
        let typed = typed.filter(|_| !self.is_on(USUAL_TOLERANCES));
        typed.unwrap_or_else(|| self.usual_number(name))
    }

    fn usual_number(&self, name: &str) -> f64 {
        let mut controls = self.kind.into_iter().flat_map(|kind| kind.controls());
        let found = controls.find_map(|control| match control {
            Number(id, _, usual) if *id == name => Some(*usual),
            _ => None,
        });
        found.unwrap_or_default()
    }

    /// Take one edit of the panel. A number that cannot be read is an error, and the last one stays.
    pub(super) fn edit(
        &mut self,
        name: &str,
        value: &PanelValue,
        units: &UnitsOfMeasure,
    ) -> Result<(), String> {
        match name {
            RESET => *self = Self::of(self.kind),
            ALL_ON => self.switch_all(true),
            ALL_OFF => self.switch_all(false),
            _ => return self.edit_field(name, value, units),
        }
        Ok(())
    }

    fn switch_all(&mut self, on: bool) {
        for control in self.kind.into_iter().flat_map(|kind| kind.controls()) {
            if let Switch(name, _) = control {
                self.changed.insert(name, PanelValue::Toggle(on));
            }
        }
    }

    fn edit_field(
        &mut self,
        name: &str,
        value: &PanelValue,
        units: &UnitsOfMeasure,
    ) -> Result<(), String> {
        for control in self.kind.into_iter().flat_map(|kind| kind.controls()) {
            match control {
                Number(id, dimension, _) if *id == name => {
                    let read = read_number(id, value, *dimension, units)?;
                    self.numbers.insert(id, read);
                }
                Switch(id, _) | Choice(id, ..) | Text(id) if *id == name => {
                    self.changed.insert(id, value.clone());
                }
                _ => {}
            }
        }
        Ok(())
    }

    /// All filters of the components are off, thus the tool can pick nothing.
    fn picks_nothing(&self) -> bool {
        let controls = self.kind.map(PanelKind::controls).unwrap_or_default();
        let mut switches = controls.iter().filter_map(|control| match control {
            Switch(name, _) => Some(*name),
            _ => None,
        });
        self.kind == Some(PanelKind::Components) && !switches.any(|name| self.is_on(name))
    }

    /// The panel of `tool`; `None` for a tool without options.
    pub(super) fn panel(
        &self,
        tool: &PickTool,
        units: &UnitsOfMeasure,
    ) -> Option<PropertyPanelSpec> {
        let kind = self.kind?;
        let is_chain = kind == PanelKind::Chain;
        let word = if is_chain { "Control" } else { "Options" };
        let mut panel = PropertyPanelSpec::new(tool.command, format!("{} {word}", tool.name));
        panel.sections.push(self.section(kind, units));
        let can_accept = !is_chain && !self.picks_nothing();
        (panel.actions.can_ok, panel.actions.can_apply) = (can_accept, can_accept);
        if is_chain {
            self.finish_chain_panel(&mut panel);
        }
        Some(panel)
    }

    fn section(&self, kind: PanelKind, units: &UnitsOfMeasure) -> PanelSection {
        let controls = kind.controls().iter();
        PanelSection {
            id: "main".into(),
            title: "Options".into(),
            collapsed: false,
            controls: controls
                .map(|control| self.control(control, units))
                .collect(),
        }
    }

    /// The chain follows each change at once, thus its panel has only a button that closes it.
    fn finish_chain_panel(&self, panel: &mut PropertyPanelSpec) {
        panel.actions.cancel_label = "Close";
        let free = !self.is_on(USUAL_TOLERANCES);
        for name in [GAP, ANGLE] {
            panel.set_enabled(name, free);
        }
    }

    fn control(&self, control: &Control, units: &UnitsOfMeasure) -> PanelControlSpec {
        match *control {
            Choice(name, options, _, radio) => self.choice_control(name, options, radio),
            Number(name, dimension, _) => PanelControlSpec::QuantityInput {
                id: name.into(),
                label: name.into(),
                dimension,
                expression: number_text(self.number(name), dimension, units),
                parameter_menu: false,
            },
            Text(name) => text_control(name, self.name().unwrap_or_default()),
            Switch(name, _) => switch_control(name, self.is_on(name)),
            Button(name) => button_control(name),
            Note(text) => note_control(text),
        }
    }

    fn choice_control(&self, name: &str, options: &[&str], radio: bool) -> PanelControlSpec {
        PanelControlSpec::EnumChoice {
            id: name.into(),
            label: name.into(),
            options: options.iter().map(|option| (*option).into()).collect(),
            selected: self.choice(name),
            radio,
        }
    }
}

fn switch_control(name: &str, checked: bool) -> PanelControlSpec {
    PanelControlSpec::Toggle {
        id: name.into(),
        label: name.into(),
        checked,
    }
}

fn text_control(name: &str, text: &str) -> PanelControlSpec {
    PanelControlSpec::TextInput {
        id: name.into(),
        label: name.into(),
        value: text.into(),
        required: false,
    }
}

fn button_control(name: &str) -> PanelControlSpec {
    PanelControlSpec::Button {
        id: name.into(),
        label: name.into(),
        enabled: true,
    }
}

fn note_control(text: &str) -> PanelControlSpec {
    PanelControlSpec::Note {
        id: "prompt".into(),
        text: text.into(),
    }
}

fn number_text(value: f64, dimension: Dimension, units: &UnitsOfMeasure) -> String {
    let quantity = oblikovati_foundation::Quantity::new(value, dimension);
    let shown = units.to_preferred(quantity);
    format!("{shown:.4} {}", units.preferred_name(dimension))
}

fn read_number(
    name: &str,
    value: &PanelValue,
    dimension: Dimension,
    units: &UnitsOfMeasure,
) -> Result<f64, String> {
    let text = match value {
        PanelValue::Expression(text) | PanelValue::Text(text) => text.as_str(),
        _ => "",
    };
    let read = units.parse(text, dimension).ok().map(|read| read.value);
    let read = read.filter(|read| *read >= 0.0);
    read.ok_or_else(|| format!("{name} {text:?}: expected a positive number with a unit"))
}

#[cfg(test)]
#[path = "options_tests.rs"]
mod tests;

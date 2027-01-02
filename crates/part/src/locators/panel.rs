// SPDX-License-Identifier: GPL-2.0-only
//! The option panel of the tools that measure (#4405).

use super::{
    LocatorKind, LocatorOptions, LocatorTool,
    angle_comb::AUTO_SCALE,
    angular::{CHAIN_SELECT, angular_sections, disable_waiting_fields, pick_buttons},
    comb_options::{self, INVERT, comb_sections, disable_automatic_fields},
    contact_analysis::add_contact_sliders,
    continuity::{EDGE_LABELS, MAX_LABELS, PERSISTENCE, continuity_sections},
    curve_continuity::{SIMPLE, curve_continuity_sections},
    curve_deviation::{CONNECT, curve_deviation_sections, disable_waiting_range},
    deviation::{COMB, MAX, MEAN, MIN},
    deviation_map::{ABSOLUTE, BANDS, complete_map_panel},
    document::refused,
    gap::{CHAIN, GUIDE, MODIFY_RANGE, gap_sections_of_panel},
    interior::INTERIOR,
    list_field::{PICK, is_choice},
    min_max_curvature::curvature_sections,
    model_check_panel::is_check_switch,
    number_field::number_field,
    paint::painted_sections,
    subdiv_check_fields::is_cage_switch,
    surface_curve_panel::{AUTO_UPDATE, HISTORY, POINT, UPDATE, complete_curve_panel},
    tool_of_command,
};
use crate::document::PartDocument;
use oblikovati_command_core::{PanelControlSpec, PanelSection, PanelValue, PropertyPanelSpec};
use oblikovati_foundation::{Dimension, DomainError, UnitsOfMeasure};

pub(super) const MODE: &str = "mode";
pub(super) const PREFIX: &str = "prefix";
const RESET: &str = "reset";
pub(super) const TEXT: &str = "text";
pub(super) const START: &str = "start";
pub(super) const END: &str = "end";
const TRUE: &str = "True";
pub(super) const PROJECTED: &str = "Projected";

/// The switches that a locator keeps by their name.
const SWITCHES: [&str; 20] = [
    AUTO_UPDATE,
    HISTORY,
    POINT,
    ABSOLUTE,
    BANDS,
    MIN,
    MEAN,
    MAX,
    COMB,
    CHAIN,
    GUIDE,
    MODIFY_RANGE,
    PERSISTENCE,
    MAX_LABELS,
    EDGE_LABELS,
    SIMPLE,
    AUTO_SCALE,
    CHAIN_SELECT,
    INTERIOR,
    CONNECT,
];

fn is_switch(item: &str) -> bool {
    SWITCHES.contains(&item)
        || comb_options::SWITCHES.contains(&item)
        || is_check_switch(item)
        || is_cage_switch(item)
}

fn not_an_option(field: &str, value: &PanelValue) -> DomainError {
    let subject = format!("locator option {field:?} with {value:?}");
    refused(subject, "an option of the panel")
}

impl LocatorOptions {
    /// The usual options with the `fields` of the panel that the user changed.
    pub(super) fn chosen(
        fields: &[(String, PanelValue)],
        view: [f64; 3],
        units: &UnitsOfMeasure,
    ) -> Result<Self, DomainError> {
        Self::default().with(fields, view, units)
    }

    /// These options with the `fields` of the panel that the user changed.
    pub(super) fn with(
        mut self,
        fields: &[(String, PanelValue)],
        view: [f64; 3],
        units: &UnitsOfMeasure,
    ) -> Result<Self, DomainError> {
        for (field, value) in fields {
            self.take(field, value, (view, units))?;
        }
        Ok(self)
    }

    /// The options of an open panel. A field that the user still types has no correct value for a
    /// moment, and it must not change the other ones.
    pub(super) fn shown(fields: &[(String, PanelValue)], units: &UnitsOfMeasure) -> Self {
        Self::default().with_correct(fields, units)
    }

    /// As [`Self::with`], without the fields that have no correct value.
    pub(super) fn with_correct(
        self,
        fields: &[(String, PanelValue)],
        units: &UnitsOfMeasure,
    ) -> Self {
        let mut options = self;
        // The view is not important here, because the panel shows only the mode.
        let view = [0.0, 0.0, 1.0];
        for (field, value) in fields {
            let mut next = options.clone();
            if next.take(field, value, (view, units)).is_ok() {
                options = next;
            }
        }
        options
    }

    fn take(
        &mut self,
        field: &str,
        value: &PanelValue,
        (view, units): ([f64; 3], &UnitsOfMeasure),
    ) -> Result<(), DomainError> {
        let Some(number) = number_field(field) else {
            return self.set(field, value, view);
        };
        let value = number.read(value, units)?;
        self.numbers.insert(field.to_owned(), value);
        Ok(())
    }

    fn project(&mut self, mode: &str, view: [f64; 3]) {
        self.projected_along = (mode == PROJECTED).then_some(view);
    }

    fn set(&mut self, field: &str, value: &PanelValue, view: [f64; 3]) -> Result<(), DomainError> {
        match (field, value) {
            (MODE, PanelValue::Choice(mode)) => self.project(mode, view),
            (field, PanelValue::Choice(chosen)) if is_choice(field, chosen) => {
                self.choices.insert(field.to_owned(), chosen.clone());
            }
            (PREFIX, PanelValue::Toggle(shown)) => self.show_prefix = *shown,
            (TEXT, PanelValue::Text(words)) => self.text.clone_from(words),
            (RESET, _) => *self = Self::default(),
            (INVERT, _) => self.invert_comb(),
            // The view measures again, and the options stay.
            (UPDATE, _) => {}
            (item, PanelValue::Toggle(shown)) if is_switch(item) => {
                self.switched.insert(field.to_owned(), *shown);
            }
            (START | END, value) => self.set_range(field, value)?,
            _ => return Err(not_an_option(field, value)),
        }
        Ok(())
    }

    /// A second press removes the first one.
    fn invert_comb(&mut self) {
        if self.switched.remove(INVERT).is_none() {
            self.switched.insert(INVERT.to_owned(), true);
        }
    }

    fn set_range(&mut self, field: &str, value: &PanelValue) -> Result<(), DomainError> {
        let typed = match value {
            PanelValue::Expression(typed) | PanelValue::Text(typed) => typed.trim().parse().ok(),
            PanelValue::Quantity(typed) => Some(typed.value),
            _ => None,
        };
        let mut range = self.part();
        range[usize::from(field == END)] = typed.unwrap_or(f64::NAN);
        let is_part = 0.0 <= range[0] && range[0] < range[1] && range[1] <= 1.0;
        if !is_part {
            let subject = format!("{field} of the range with {value:?}");
            return Err(refused(subject, "0 <= start < end <= 1"));
        }
        self.range = (range != WHOLE).then_some(range);
        Ok(())
    }
}

/// The range of a full curve.
const WHOLE: [f64; 2] = [0.0, 1.0];

impl LocatorTool {
    pub(super) fn panel_spec(
        &self,
        options: &LocatorOptions,
        units: &UnitsOfMeasure,
        picked: usize,
    ) -> Option<PropertyPanelSpec> {
        let mut panel = PropertyPanelSpec::new(self.command, self.panel?);
        panel.sections = self.sections(options, units, picked);
        match self.kind {
            LocatorKind::SurfaceContinuity => panel.actions.ok_label = "Go",
            LocatorKind::CurveCurvature => disable_automatic_fields(&mut panel, options),
            LocatorKind::DeviationMap => complete_map_panel(&mut panel, options, units),
            LocatorKind::ContactAnalysis => add_contact_sliders(&mut panel, units),
            LocatorKind::CurveDeviation => disable_waiting_range(&mut panel, options, picked),
            LocatorKind::AngularDeviation => disable_waiting_fields(&mut panel, options, picked),
            kind if kind.draws_curves() => complete_curve_panel(kind, &mut panel, picked),
            _ => {}
        }
        Some(panel)
    }

    fn sections(
        &self,
        options: &LocatorOptions,
        units: &UnitsOfMeasure,
        picked: usize,
    ) -> Vec<PanelSection> {
        let between_curves = || curve_deviation_sections(options, self.curve_controls(options));
        match self.kind {
            LocatorKind::AngularDeviation => angular_sections(options, units, picked),
            LocatorKind::GapCheck => gap_sections_of_panel(options, units),
            LocatorKind::CurveDeviation => between_curves(),
            LocatorKind::PlaneDeviation => vec![self.plane_section(options, picked)],
            LocatorKind::MinMaxCurvature => curvature_sections(options),
            kind if kind.is_drawn_on_surfaces() => painted_sections(kind, options, units),
            LocatorKind::SurfaceContinuity => continuity_sections(options, units),
            LocatorKind::CurveCurvature => comb_sections(options, units),
            LocatorKind::CurveContinuity => curve_continuity_sections(options, units),
            _ => vec![section("options", "Options", self.controls(options))],
        }
    }

    fn plane_section(&self, options: &LocatorOptions, picked: usize) -> PanelSection {
        let mut controls = self.range_controls(options);
        controls.insert(0, PICK.control(options));
        // The buttons for the items have Reset too.
        controls.pop();
        controls.extend(pick_buttons(picked));
        section("options", "Options", controls)
    }

    fn mode_label(&self) -> &'static str {
        match self.kind {
            LocatorKind::Angle => "Angle",
            _ => "Length",
        }
    }

    fn controls(&self, options: &LocatorOptions) -> Vec<PanelControlSpec> {
        match self.kind {
            LocatorKind::Annotation => vec![text_field(&options.text)],
            kind if kind.has_range() => self.range_controls(options),
            _ => self.value_controls(options),
        }
    }

    fn value_controls(&self, options: &LocatorOptions) -> Vec<PanelControlSpec> {
        let has_prefix = self.kind != LocatorKind::ClosestPoint;
        let prefix = PanelControlSpec::Toggle {
            id: PREFIX.into(),
            label: "Show Prefix".into(),
            checked: options.show_prefix,
        };
        let prefix = has_prefix.then_some(prefix);
        let shown = [
            Some(self.mode_choice(options)),
            prefix,
            Some(reset_button()),
        ];
        shown.into_iter().flatten().collect()
    }

    fn range_controls(&self, options: &LocatorOptions) -> Vec<PanelControlSpec> {
        let shown = |item: &str| {
            let label = format!("Show {item}");
            switch(item, &label, self.kind.shows(options, item))
        };
        let items = match self.kind {
            // The corners of a mesh have no equal parts of its area, thus their mean has no meaning.
            LocatorKind::MeshDeviation => &[MIN, MAX, COMB][..],
            _ => &[MIN, MEAN, MAX, COMB],
        };
        let mut controls: Vec<_> = items.iter().copied().map(shown).collect();
        controls.push(reset_button());
        controls
    }

    /// The last section of the panel has the Reset button.
    fn curve_controls(&self, options: &LocatorOptions) -> Vec<PanelControlSpec> {
        let mut controls = self.range_controls(options);
        controls.pop();
        controls.insert(0, self.mode_choice(options));
        controls
    }

    fn mode_choice(&self, options: &LocatorOptions) -> PanelControlSpec {
        let selected = options.projected_along.map_or(TRUE, |_| PROJECTED);
        PanelControlSpec::EnumChoice {
            id: MODE.into(),
            label: self.mode_label().into(),
            options: [TRUE, PROJECTED].map(String::from).to_vec(),
            selected: selected.into(),
            radio: false,
        }
    }
}

pub(super) fn section(id: &str, title: &str, controls: Vec<PanelControlSpec>) -> PanelSection {
    PanelSection {
        id: id.into(),
        title: title.into(),
        collapsed: false,
        controls,
    }
}

pub(super) fn switch(id: &str, label: &str, checked: bool) -> PanelControlSpec {
    PanelControlSpec::Toggle {
        id: id.into(),
        label: label.into(),
        checked,
    }
}

pub(super) fn range_fields(options: &LocatorOptions) -> [PanelControlSpec; 2] {
    let [start, end] = options.part();
    [(START, "Start", start), (END, "End", end)].map(part_field)
}

fn part_field((id, label, part): (&str, &str, f64)) -> PanelControlSpec {
    PanelControlSpec::QuantityInput {
        id: id.into(),
        label: label.into(),
        dimension: Dimension::Unitless,
        expression: format!("{part:.4}"),
        parameter_menu: false,
    }
}

fn text_field(words: &str) -> PanelControlSpec {
    PanelControlSpec::TextInput {
        id: TEXT.into(),
        label: "Text".into(),
        value: words.into(),
        required: false,
    }
}

/// A button that gives each option its usual value.
pub(super) fn reset_button() -> PanelControlSpec {
    button(RESET, "Reset", true)
}

pub(super) fn button(id: &str, label: &str, enabled: bool) -> PanelControlSpec {
    PanelControlSpec::Button {
        id: id.into(),
        label: label.into(),
        enabled,
    }
}

impl PartDocument {
    /// The option panel of the tool `command` with the chosen `options` after `picked` clicks: `None` when the command
    /// does not measure, and `Some(None)` when the tool has no options.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::PartDocument;
    /// let doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// assert_eq!(doc.locator_panel("View.Fit", &[], 0), None);
    /// assert_eq!(doc.locator_panel("Inspect.MeasureRadius", &[], 0), Some(None));
    /// ```
    pub fn locator_panel(
        &self,
        command: &str,
        options: &[(String, PanelValue)],
        picked: usize,
    ) -> Option<Option<PropertyPanelSpec>> {
        let tool = tool_of_command(command)?;
        let units = self.parameters().units();
        Some(tool.panel_spec(&LocatorOptions::shown(options, units), units, picked))
    }

    /// What the user must select next for the tool `command` after `count` items; `None` when the
    /// tool has all items that it needs with the `options`.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::PartDocument;
    /// let doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let prompt = doc.locator_prompt("Inspect.MeasureDistance", 1, &[]);
    /// assert_eq!(prompt, Some("Select the second point"));
    /// ```
    pub fn locator_prompt(
        &self,
        command: &str,
        count: usize,
        options: &[(String, PanelValue)],
    ) -> Option<&'static str> {
        let chosen = LocatorOptions::shown(options, self.parameters().units());
        let slots = tool_of_command(command)?.wanted_slots(&chosen);
        slots.get(count).map(|(_, prompt)| *prompt)
    }

    /// Whether the tool `command` measures all objects with these `options`, thus the user selects none.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::PartDocument;
    /// let doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// assert!(doc.locator_takes_no_item("Inspect.MinMaxCurvature", &[]));
    /// assert!(!doc.locator_takes_no_item("Inspect.MeasureDistance", &[]));
    /// ```
    pub fn locator_takes_no_item(&self, command: &str, options: &[(String, PanelValue)]) -> bool {
        let chosen = LocatorOptions::shown(options, self.parameters().units());
        tool_of_command(command).is_some_and(|tool| tool.wanted_slots(&chosen).is_empty())
    }

    /// Whether a click adds an item to a locator of the tool `command` that has all items that it needs.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::PartDocument;
    /// let doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// assert!(doc.locator_takes_more_items("Inspect.MinMaxCurvature", &[]));
    /// assert!(!doc.locator_takes_more_items("Inspect.MeasureDistance", &[]));
    /// ```
    pub fn locator_takes_more_items(
        &self,
        command: &str,
        options: &[(String, PanelValue)],
    ) -> bool {
        let chosen = LocatorOptions::shown(options, self.parameters().units());
        tool_of_command(command).is_some_and(|tool| tool.takes_more(&chosen))
    }
}

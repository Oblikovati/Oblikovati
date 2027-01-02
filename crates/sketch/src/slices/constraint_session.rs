// SPDX-License-Identifier: GPL-2.0-only
//! The interactive session of one sketch constraint. It holds the entities that the user selected,
//! so the constraint always applies to them (#4308).

use super::{
    SketchConstraintKind, SketchConstraintSlice,
    constraint_meta::constraint_meta,
    dimension_measure::{AUTOMATIC, MEASURE_FIELD, MEASURES},
    line_midpoint::MIDPOINTS,
};
use oblikovati_command_core::{
    CommandToken, InteractiveTool, PanelControlSpec, PanelSection, PanelValue, PropertyPanelSpec,
    SelectorKind, ToolLaunchMode, ToolPick, ToolStepOutcome,
};
use std::collections::BTreeMap;

/// The place of the text of a dimension: two sketch coordinates with a comma between them.
pub(super) const TEXT_PLACE: &str = "text_place";
/// The role of a pick on a point of the sketch, such as a line end.
const SKETCH_POINT_ROLE: &str = "point";

pub(super) fn create_constraint_tool(
    kind: SketchConstraintKind,
    mode: ToolLaunchMode,
) -> Box<dyn InteractiveTool> {
    Box::new(SketchConstraintTool {
        kind,
        mode,
        entities: Vec::new(),
        points: 0,
        midpoints: Vec::new(),
        value: String::new(),
        driven: false,
        measure: AUTOMATIC.into(),
        text_place: None,
        dim_focused: false,
    })
}

struct SketchConstraintTool {
    kind: SketchConstraintKind,
    mode: ToolLaunchMode,
    entities: Vec<String>,
    /// How many of the picks are sketch points.
    points: usize,
    /// The picked lines and arcs that stand for their midpoint.
    midpoints: Vec<String>,
    /// The typed dimension; empty means the measured size.
    value: String,
    /// The dimension shows the size and does not set it.
    driven: bool,
    /// The size that the dimension measures, such as the radius of a circle.
    measure: String,
    /// The free place that the user clicked for the text of the dimension.
    text_place: Option<[f64; 2]>,
    dim_focused: bool,
}

impl SketchConstraintTool {
    fn is_dimension(&self) -> bool {
        self.kind == SketchConstraintKind::GeneralDimension
    }

    fn proceed(&self, message: &str) -> ToolStepOutcome {
        ToolStepOutcome::Continue {
            prompt: self.prompt().into(),
            message: Some(message.into()),
        }
    }

    fn reject(&self, reason: impl std::fmt::Display) -> ToolStepOutcome {
        ToolStepOutcome::Rejected {
            reason: format!("{}: {reason}", self.command_id()),
        }
    }

    fn gives_direction(&self) -> bool {
        SketchConstraintSlice::new(self.kind).relates_handles()
    }

    /// A line that is fixed, or that comes after a point, cannot be horizontal by itself.
    fn takes_midpoint(&self, role: &str) -> bool {
        match role {
            SketchConstraintSlice::FIXED_MIDPOINT_ROLE => self.gives_direction(),
            SketchConstraintSlice::MIDPOINT_ROLE => self.gives_direction() && self.points > 0,
            SketchConstraintSlice::ARC_MIDPOINT_ROLE => {
                self.is_dimension() || self.gives_direction()
            }
            _ => false,
        }
    }

    /// The midpoint of an arc and the arc itself are two different picks.
    fn has_pick(&self, id: &String, is_midpoint: bool) -> bool {
        let picks = self.entities.iter().filter(|held| *held == id).count();
        let midpoints = self.midpoints.iter().filter(|held| *held == id).count();
        match is_midpoint {
            true => midpoints > 0,
            false => picks > midpoints,
        }
    }

    /// One line can be horizontal or vertical, but one point can not.
    fn needed(&self) -> usize {
        if self.gives_direction() && self.points > 0 {
            return 2;
        }
        constraint_meta(self.kind).min_entities
    }

    fn select(&mut self, id: &str, role: &str) -> ToolStepOutcome {
        let id = id.split('@').next().unwrap_or(id).to_owned();
        let is_midpoint = self.takes_midpoint(role);
        if self.has_pick(&id, is_midpoint) {
            return self.reject(format_args!(
                "expected a different entity, got {id:?} again"
            ));
        }
        if is_midpoint {
            self.midpoints.push(id.clone());
        }
        self.entities.push(id);
        self.points += usize::from(is_midpoint || role == SKETCH_POINT_ROLE);
        self.dim_focused = self.is_dimension();
        // A dimension waits for its value, or for one more entity.
        if !self.is_dimension() && self.entities.len() >= self.needed() {
            return self.on_enter();
        }
        self.proceed("Entity selected")
    }

    /// A click beside the geometry says where the text goes, and finishes the dimension.
    fn place_text(&mut self, at: [f64; 2]) -> ToolStepOutcome {
        self.text_place = Some(at);
        self.on_enter()
    }

    fn set_value(&mut self, value: String) -> ToolStepOutcome {
        self.value = value;
        self.dim_focused = true;
        self.proceed("Dimension value changed")
    }

    fn controls(&self) -> Vec<PanelControlSpec> {
        let min_count = self.needed();
        let mut controls = vec![PanelControlSpec::Selector {
            id: "entities".into(),
            label: "Entities".into(),
            kind: SelectorKind::SketchEntity,
            min_count,
            max_count: Some(min_count.max(2)),
            selected_count: self.entities.len(),
        }];
        if self.is_dimension() {
            self.push_dimension_controls(&mut controls);
        }
        controls
    }

    fn push_dimension_controls(&self, controls: &mut Vec<PanelControlSpec>) {
        controls.push(PanelControlSpec::TextInput {
            id: "value".into(),
            label: "Size (optional)".into(),
            value: self.value.clone(),
            required: false,
        });
        controls.push(PanelControlSpec::EnumChoice {
            id: MEASURE_FIELD.into(),
            label: "Measure".into(),
            options: MEASURES.map(String::from).to_vec(),
            selected: self.measure.clone(),
            radio: false,
        });
        controls.push(PanelControlSpec::Toggle {
            id: "driven".into(),
            label: "Driven".into(),
            checked: self.driven,
        });
    }

    fn edit_dimension_field(
        &mut self,
        field_id: &str,
        value: &PanelValue,
    ) -> Option<ToolStepOutcome> {
        match (field_id, value) {
            ("value", PanelValue::Expression(raw) | PanelValue::Text(raw)) => {
                Some(self.set_value(raw.clone()))
            }
            (MEASURE_FIELD, PanelValue::Choice(m)) if MEASURES.contains(&m.as_str()) => {
                self.measure = m.clone();
                Some(self.proceed("Option changed"))
            }
            ("driven", PanelValue::Toggle(on)) => {
                self.driven = *on;
                Some(self.proceed("Option changed"))
            }
            _ => None,
        }
    }
}

impl InteractiveTool for SketchConstraintTool {
    fn command_id(&self) -> &str {
        constraint_meta(self.kind).command_id
    }

    fn prompt(&self) -> &str {
        match (self.entities.len(), self.is_dimension()) {
            (0, true) => "Select an entity or two entities to dimension",
            (0, false) => "Select sketch entities to constrain",
            (1, true) => "Click the place of the text, type the value, or select a second entity",
            (_, true) => "Click the place of the text, or type the value",
            (_, false) => "Select the next entity",
        }
    }

    fn options(&self) -> &[&str] {
        &["Done"]
    }

    fn panel_spec(&self) -> PropertyPanelSpec {
        let meta = constraint_meta(self.kind);
        let mut spec = PropertyPanelSpec::new(meta.command_id, meta.label);
        spec.sections.push(PanelSection {
            id: "constraint_inputs".into(),
            title: meta.label.into(),
            collapsed: false,
            controls: self.controls(),
        });
        spec
    }

    fn commit_values(&self) -> BTreeMap<String, PanelValue> {
        let entities = PanelValue::Selection(self.entities.clone());
        let mut values = BTreeMap::from([("entities".to_owned(), entities)]);
        if !self.midpoints.is_empty() {
            values.insert(MIDPOINTS.into(), PanelValue::Text(self.midpoints.join(",")));
        }
        if self.is_dimension() {
            values.insert("value".into(), PanelValue::Expression(self.value.clone()));
            values.insert(
                MEASURE_FIELD.into(),
                PanelValue::Choice(self.measure.clone()),
            );
            values.insert("driven".into(), PanelValue::Toggle(self.driven));
            if let Some(at) = self.text_place {
                SketchConstraintSlice::place_dimension_text(&mut values, at);
            }
        }
        values
    }

    fn dimension_input_focused(&self) -> bool {
        self.dim_focused
    }

    fn launch_mode(&self) -> ToolLaunchMode {
        self.mode
    }

    fn on_viewport_pick(&mut self, pick: ToolPick) -> ToolStepOutcome {
        match pick {
            ToolPick::Entity { id, role } => self.select(&id, &role),
            ToolPick::Point2D(at) if self.is_dimension() => self.place_text(at),
            other => self.reject(format_args!("expected a sketch entity, got {other:?}")),
        }
    }

    fn on_panel_edit(&mut self, field_id: &str, value: PanelValue) -> ToolStepOutcome {
        if let ("entities", PanelValue::Selection(ids)) = (field_id, &value) {
            self.entities = ids.clone();
            self.midpoints.retain(|line| ids.contains(line));
            self.points = self.midpoints.len();
            self.dim_focused = self.is_dimension() && !self.entities.is_empty();
            return self.proceed("Selection changed");
        }
        if self.is_dimension()
            && let Some(outcome) = self.edit_dimension_field(field_id, &value)
        {
            return outcome;
        }
        self.reject(format_args!(
            "expected a field of this constraint, got {field_id:?} = {value:?}"
        ))
    }

    fn on_command_token(&mut self, token: &CommandToken) -> ToolStepOutcome {
        match token {
            CommandToken::Value(value) if self.is_dimension() && *value > 0.0 => {
                self.set_value(value.to_string())
            }
            CommandToken::Keyword(word) if word.eq_ignore_ascii_case("done") => self.on_enter(),
            other => self.reject(format_args!(
                "expected a positive dimension value or Done, got {other:?}"
            )),
        }
    }

    fn on_enter(&mut self) -> ToolStepOutcome {
        let (needed, selected) = (self.needed(), self.entities.len());
        if selected < needed {
            return self.reject(format_args!("expected {needed} entities, got {selected}"));
        }
        self.dim_focused = false;
        ToolStepOutcome::Committed {
            message: constraint_meta(self.kind).label.into(),
        }
    }

    fn on_escape(&mut self) -> ToolStepOutcome {
        self.dim_focused = false;
        ToolStepOutcome::Cancelled {
            message: format!("Cancelled {}", constraint_meta(self.kind).label),
        }
    }
}

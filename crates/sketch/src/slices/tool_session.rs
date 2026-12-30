// SPDX-License-Identifier: GPL-2.0-only
//! The interactive session of one 2D sketch tool. Viewport picks, panel edits, and command line
//! words all fill the same [`SketchToolRecipe`].

use super::{
    SketchToolKind, block_stage,
    chamfer_shape::{self, follow_field},
    equation_shape, pattern_stage,
    polygon_shape::{CIRCUMSCRIBED, is_circumscribed, wrong_sides},
    tool_fields::{ToolPicks, fields_for, picks_for, typed_shape, unknown_choice},
    tool_meta::meta_for,
    tool_panel::{blends_corner, build_tool_panel, panel_has_control},
    tool_prompts::next_prompt,
    tool_recipe::{
        CHAIN, MOUSE_POSITION, ON_CURVE, SketchToolRecipe, TANGENT_ARC, TYPED_ANGLE, TYPED_LENGTH,
    },
    tool_steps::{has_typed_width, step_fields},
    transform_stage as stage,
};
use oblikovati_command_core::{
    CommandCoord, CommandToken, InteractiveTool, PanelValue, PropertyPanelSpec, ToolLaunchMode,
    ToolPick, ToolStepOutcome,
};
use std::collections::BTreeMap;

/// The role of a pick on a point of the sketch, such as a line end.
const SKETCH_POINT_ROLE: &str = "point";

/// Active headless tool session for one [`SketchToolKind`].
pub(crate) struct SketchInteractiveTool {
    mode: ToolLaunchMode,
    pub(super) recipe: SketchToolRecipe,
    picks: ToolPicks,
    /// How many fields the command line filled; the next number goes to the next field.
    typed_fields: usize,
    dim_focused: bool,
}

impl SketchInteractiveTool {
    pub(crate) fn new(kind: SketchToolKind, mode: ToolLaunchMode) -> Self {
        Self {
            mode,
            recipe: SketchToolRecipe::new(kind),
            picks: picks_for(kind),
            typed_fields: 0,
            dim_focused: false,
        }
    }

    fn kind(&self) -> SketchToolKind {
        self.recipe.kind
    }

    fn reject(&self, reason: impl std::fmt::Display) -> ToolStepOutcome {
        ToolStepOutcome::Rejected {
            reason: format!("{}: {reason}", self.command_id()),
        }
    }

    fn proceed(&self, message: &str) -> ToolStepOutcome {
        ToolStepOutcome::Continue {
            prompt: self.prompt().into(),
            message: Some(message.into()),
        }
    }

    /// Keys without a click go to the size of this step. A step without a size leaves them to the
    /// command aliases.
    fn takes_typed_size(&self) -> bool {
        let waits_for_center =
            self.kind() == SketchToolKind::Rotate && self.recipe.points.is_empty();
        !waits_for_center
            && meta_for(self.kind()).supports_dim_input
            && step_fields(&self.recipe).next().is_some()
    }

    /// Finish when this pick was the last one that the tool needs.
    fn after_pick(&mut self, message: &str) -> ToolStepOutcome {
        self.dim_focused = self.takes_typed_size();
        let is_staged_wait = stage::waits_for_angle(&mut self.recipe);
        if self.picks.finishes && !is_staged_wait && self.missing().is_none() {
            return self.on_enter();
        }
        self.proceed(message)
    }

    /// A free position is of no use for this step. A click on empty space then keeps the prompt.
    fn needs_entity(&self) -> bool {
        self.picks.points == 0 && !block_stage::takes_insertion(&self.recipe)
    }

    fn add_point(&mut self, point: String) -> ToolStepOutcome {
        if block_stage::takes_insertion(&self.recipe) {
            block_stage::set_insertion(&mut self.recipe, point);
            return self.proceed("Insertion point selected");
        }
        if self.needs_entity() {
            return self.reject(format_args!(
                "expected a selected entity, got point {point:?}"
            ));
        }
        if stage::has_center(&self.recipe) {
            return self.proceed("The rotation has its center");
        }
        if self.recipe.arc {
            return self.add_arc_end(&point);
        }
        self.add_position(point)
    }

    fn add_position(&mut self, point: String) -> ToolStepOutcome {
        if self.recipe.points.is_empty() {
            self.recipe.chain.clear();
        }
        let point = self.with_typed_sizes(point);
        let first_field = step_fields(&self.recipe).map(|field| field.id).next();
        self.recipe.points.push(point);
        if step_fields(&self.recipe).map(|field| field.id).next() != first_field {
            self.typed_fields = 0;
        }
        self.after_pick("Point added")
    }

    /// The next segment is a line again after each arc.
    fn add_arc_end(&mut self, point: &str) -> ToolStepOutcome {
        let picks = self.recipe.points.len();
        if picks < 2 && self.recipe.chain.is_empty() {
            return self.reject(format_args!(
                "expected a line before the tangent arc, got {picks} points"
            ));
        }
        let sizes = ["primary", "angle"].map(|id| self.recipe.text(id));
        if let Some(size) = sizes.into_iter().find(|size| !size.is_empty()) {
            return self.reject(format_args!(
                "expected no typed size for a tangent arc, got {size:?}"
            ));
        }
        self.recipe.arc = false;
        self.recipe.points.push(format!("{TANGENT_ARC}{point}"));
        self.after_pick("Tangent arc added")
    }

    /// The sizes that the user typed belong to the next line of the chain only.
    fn with_typed_sizes(&mut self, mut point: String) -> String {
        if self.kind() != SketchToolKind::Line || self.recipe.points.is_empty() {
            return point;
        }
        for (id, mark) in [("primary", TYPED_LENGTH), ("angle", TYPED_ANGLE)] {
            let typed = self.recipe.text(id).to_owned();
            if !typed.is_empty() {
                self.recipe.fields.insert(id.into(), String::new());
                point = format!("{point}{mark}{typed}");
            }
        }
        self.typed_fields = 0;
        point
    }

    /// The segments to the corners `chain` are in the sketch now. The next one starts at the last
    /// corner, and a chain that is closed has no next one. One corner alone is the pick that
    /// starts a chain: the sketch has no segment yet.
    fn continue_chain(&mut self, mut chain: Vec<String>) -> ToolStepOutcome {
        if chain.len() == 1 {
            self.recipe.points = std::mem::take(&mut chain);
            self.recipe.chain = chain;
            return self.proceed("Line start kept");
        }
        let is_closed = chain.len() > 1 && chain.first() == chain.last();
        let next = chain.last().filter(|_| !is_closed).cloned();
        self.recipe.points = next.into_iter().collect();
        self.recipe.chain = chain;
        self.proceed("Line added")
    }

    /// Enter and Escape end a chain without a change: its segments are in the sketch.
    fn end_chain(&self) -> Option<ToolStepOutcome> {
        let has_pick = self.recipe.points.len() > 1;
        (!has_pick && !self.recipe.chain.is_empty()).then(|| ToolStepOutcome::Cancelled {
            message: meta_for(self.kind()).label.into(),
        })
    }

    fn close_chain(&mut self) -> ToolStepOutcome {
        match self.recipe.chain.as_slice() {
            [] => self.recipe.closed = true,
            // The command continues with a new chain, thus this pick does not finish it.
            [start, _, _, ..] if self.recipe.points.len() == 1 => {
                self.recipe.points.push(start.clone());
                return self.proceed("Line closed");
            }
            corners => {
                let segments = corners.len() - 1;
                return self.reject(format_args!(
                    "expected at least 2 segments to close, got {segments}"
                ));
            }
        }
        self.on_enter()
    }

    fn add_entity(&mut self, id: &str, role: &str) -> ToolStepOutcome {
        let on_point = role == SKETCH_POINT_ROLE;
        let is_point_of_block = block_stage::takes_insertion(&self.recipe);
        if self.kind() == SketchToolKind::CreateBlock && !is_point_of_block {
            block_stage::toggle_geometry(&mut self.recipe, id);
            return self.after_pick("Geometry selected");
        }
        let base_point =
            !self.recipe.entities.is_empty() && (on_point || stage::selection_ended(&self.recipe));
        let takes_entities = self.picks.entities > 0 || self.kind() == SketchToolKind::Centerline;
        if takes_entities && !is_point_of_block && !(base_point && self.picks.points > 0) {
            if on_point && blends_corner(self.kind()) && self.recipe.entities.is_empty() {
                // A corner point stands for both of its curves.
                stage::add_entity(&mut self.recipe, id);
            }
            stage::add_entity(&mut self.recipe, id);
            return self.after_pick("Entity selected");
        }
        self.add_point_on_entity(id, on_point)
    }

    /// A pick on a sketch point, or on a place of a curve.
    fn add_point_on_entity(&mut self, id: &str, on_point: bool) -> ToolStepOutcome {
        let (entity, position) = id.split_once('@').unwrap_or((id, ""));
        if on_point {
            return self.add_point(format!("#{entity}"));
        }
        if position.is_empty() {
            return self.reject(format_args!(
                "expected a picked position, got entity {id:?}"
            ));
        }
        self.add_point(format!("{position}{ON_CURVE}{entity}"))
    }

    /// What the tool still needs, or `None` when it can finish.
    fn missing(&self) -> Option<String> {
        Self::missing_in(&self.recipe)
    }

    pub(super) fn missing_in(recipe: &SketchToolRecipe) -> Option<String> {
        let picks = picks_for(recipe.kind);
        let (entities, points) = (recipe.entities.len(), recipe.points.len());
        // Centerline changes the selected lines, or draws a new one.
        if recipe.kind == SketchToolKind::Centerline && entities > 0 {
            return None;
        }
        if entities < picks.entities {
            let expected = picks.entities;
            return Some(format!("{expected} selected entities, got {entities}"));
        }
        // Typed sizes replace all points after the first.
        let sizes = typed_shape(recipe.kind);
        let typed = !sizes.is_empty() && sizes.iter().all(|id| !recipe.text(id).is_empty());
        let expected = match typed {
            true => 1,
            false => picks.points - usize::from(has_typed_width(recipe)),
        };
        (points < expected).then(|| format!("{expected} points, got {points}"))
    }

    fn set_field(&mut self, id: &str, value: String) -> ToolStepOutcome {
        if let Some(options) = unknown_choice(self.kind(), id, &value) {
            return self.reject(format_args!("expected one of {options:?}, got {value:?}"));
        }
        self.dim_focused = self.takes_typed_size();
        self.recipe.fields.insert(id.into(), value);
        follow_field(&mut self.recipe, id);
        equation_shape::follow_field(&mut self.recipe, id);
        self.proceed("Value changed")
    }

    fn set_entities(&mut self, ids: Vec<String>) -> ToolStepOutcome {
        self.recipe.entities = ids;
        self.proceed("Selection changed")
    }

    fn set_toggle(&mut self, id: &str, on: bool) -> ToolStepOutcome {
        match id {
            "construction" => self.recipe.construction = on,
            "circumscribed" => self.recipe.circumscribed = on,
            "center_point" => self.recipe.center_point = on,
            "copy" => self.recipe.copy = on,
            "arc" => self.recipe.arc = on,
            "self_symmetric" => self.recipe.self_symmetric = on,
            _ if block_stage::has_switch(self.kind(), id) => {
                block_stage::switch(&mut self.recipe, id, on);
            }
            _ if pattern_stage::has_switch(self.kind(), id) => {
                pattern_stage::switch(&mut self.recipe, id, on);
            }
            _ if is_text_switch(self.kind(), id) => stage::switch(&mut self.recipe, id, on),
            _ => return self.reject(format_args!("expected a switch, got field {id:?}")),
        }
        self.proceed("Option changed")
    }

    fn type_value(&mut self, value: f64) -> ToolStepOutcome {
        let numeric = |field: &&super::tool_fields::ToolField| {
            field.dimension != oblikovati_foundation::Dimension::Text
        };
        let numbers: Vec<_> = step_fields(&self.recipe).filter(numeric).collect();
        let Some(field) = numbers.get(self.typed_fields.min(numbers.len().saturating_sub(1)))
        else {
            return self.reject(format_args!("expected no number, got {value}"));
        };
        if let Some(wrong) = wrong_sides(&self.recipe, field.id, value) {
            return self.reject(wrong);
        }
        let outcome = self.set_field(field.id, value.to_string());
        if matches!(outcome, ToolStepOutcome::Rejected { .. }) {
            return outcome;
        }
        self.typed_fields += 1;
        self.after_pick("Value changed")
    }

    fn type_point(&mut self, coord: &CommandCoord) -> ToolStepOutcome {
        let prefix = if coord.relative { "@" } else { "" };
        self.add_point(format!("{prefix}{},{}", coord.x, coord.y))
    }

    fn type_word(&mut self, word: &str) -> ToolStepOutcome {
        let options = self.options();
        if !options
            .iter()
            .any(|option| option.eq_ignore_ascii_case(word))
        {
            return self.reject(format_args!("expected one of {options:?}, got {word:?}"));
        }
        match word.to_ascii_lowercase().as_str() {
            "done" => self.on_enter(),
            "close" => self.close_chain(),
            "undo" => self.undo_pick(),
            "inscribed" => self.set_toggle("circumscribed", false),
            "circumscribed" => self.set_toggle("circumscribed", true),
            "copy" => self.set_toggle("copy", true),
            "arc" => self.set_toggle("arc", true),
            "line" => self.set_toggle("arc", false),
            _ => self.reject(format_args!("option {word:?} is not available")),
        }
    }

    fn undo_pick(&mut self) -> ToolStepOutcome {
        if stage::is_staged(self.kind()) {
            stage::undo_selection_end(&mut self.recipe);
        }
        let removed = self
            .recipe
            .points
            .pop()
            .or_else(|| self.recipe.entities.pop());
        match removed {
            Some(_) => self.proceed("Last pick removed"),
            None => self.reject("expected a pick to remove, got none"),
        }
    }
}

impl InteractiveTool for SketchInteractiveTool {
    fn command_id(&self) -> &str {
        meta_for(self.kind()).command_id
    }

    fn prompt(&self) -> &str {
        next_prompt(&self.recipe)
    }

    fn options(&self) -> &[&str] {
        meta_for(self.kind()).options
    }

    fn panel_spec(&self) -> PropertyPanelSpec {
        build_tool_panel(&self.recipe)
    }

    fn dimension_input_focused(&self) -> bool {
        self.dim_focused
    }

    fn launch_mode(&self) -> ToolLaunchMode {
        self.mode
    }

    fn commit_values(&self) -> BTreeMap<String, PanelValue> {
        self.recipe.to_values()
    }

    fn on_viewport_pick(&mut self, pick: ToolPick) -> ToolStepOutcome {
        match pick {
            // The viewport gives sketch coordinates in centimetres.
            ToolPick::Point2D(_) if self.needs_entity() => ToolStepOutcome::Continue {
                prompt: self.prompt().into(),
                message: None,
            },
            ToolPick::Point2D([x, y]) => self.add_point(format!("{MOUSE_POSITION}{x} cm,{y} cm")),
            ToolPick::Point3D(point) => self.reject(format_args!(
                "expected a point on the sketch plane, got 3D point {point:?}"
            )),
            ToolPick::Entity { id, role } => self.add_entity(&id, &role),
        }
    }

    fn on_panel_edit(&mut self, field_id: &str, value: PanelValue) -> ToolStepOutcome {
        if let (CHAIN, PanelValue::Selection(corners)) = (field_id, &value) {
            return self.continue_chain(corners.clone());
        }
        // Each next copy starts at the same base point, and a pattern has its axis here.
        let keeps_point = stage::is_copy_or_pattern(self.kind());
        if let ("points", true, PanelValue::Selection(points)) = (field_id, keeps_point, &value) {
            self.recipe.points.clone_from(points);
            return self.proceed("Point kept");
        }
        if !has_panel_field(self, field_id) {
            return self.reject(format_args!(
                "expected a field of this tool, got {field_id:?}"
            ));
        }
        apply_panel_value(self, field_id, value)
    }

    fn on_command_token(&mut self, token: &CommandToken) -> ToolStepOutcome {
        match token {
            CommandToken::Coord(coord) => self.type_point(coord),
            CommandToken::Value(value) => self.type_value(*value),
            CommandToken::Keyword(word) => self.type_word(word),
        }
    }

    fn on_enter(&mut self) -> ToolStepOutcome {
        if let Some(ended) = self.end_chain() {
            return ended;
        }
        if stage::takes_geometry(&self.recipe) && !self.recipe.entities.is_empty() {
            stage::switch(&mut self.recipe, stage::BASE_POINT, true);
            return self.proceed("Selection ended");
        }
        if let Some(missing) = self.missing() {
            return self.reject(format_args!("expected {missing}"));
        }
        let problems = self.panel_spec().validate();
        if let Some(problem) = problems.first() {
            return self.reject(format_args!("{problem:?}"));
        }
        self.dim_focused = false;
        ToolStepOutcome::Committed {
            message: meta_for(self.kind()).label.into(),
        }
    }

    fn on_escape(&mut self) -> ToolStepOutcome {
        self.dim_focused = false;
        if let Some(ended) = self.end_chain() {
            return ended;
        }
        // Escape ends a line chain; the lines that the user drew stay.
        if self.kind() == SketchToolKind::Line && self.missing().is_none() {
            return self.on_enter();
        }
        ToolStepOutcome::Cancelled {
            message: format!("Cancelled {}", meta_for(self.kind()).label),
        }
    }
}

fn apply_panel_value(
    tool: &mut SketchInteractiveTool,
    field_id: &str,
    value: PanelValue,
) -> ToolStepOutcome {
    use PanelValue as V;
    match value {
        V::Choice(mode) if field_id == CIRCUMSCRIBED => {
            tool.set_toggle(field_id, is_circumscribed(&mode))
        }
        V::Selection(ids) if field_id == "entities" => tool.set_entities(ids),
        V::Expression(raw) | V::Text(raw) | V::Choice(raw) if field_id != "entities" => {
            tool.set_field(field_id, raw)
        }
        V::Toggle(on) => tool.set_toggle(field_id, on),
        other => tool.reject(format_args!("field {field_id:?} does not accept {other:?}")),
    }
}

fn has_panel_field(tool: &SketchInteractiveTool, field_id: &str) -> bool {
    fields_for(tool.kind())
        .iter()
        .any(|field| field.id == field_id)
        || stage::has_switch(tool.kind(), field_id)
        || pattern_stage::has_switch(tool.kind(), field_id)
        || pattern_stage::has_state(tool.kind(), field_id)
        || panel_has_control(&tool.panel_spec(), field_id)
}

/// The recipe keeps the state of this switch as a text.
fn is_text_switch(kind: SketchToolKind, id: &str) -> bool {
    stage::has_switch(kind, id) || chamfer_shape::has_switch(kind, id)
}

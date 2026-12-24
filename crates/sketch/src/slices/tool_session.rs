// SPDX-License-Identifier: GPL-2.0-only
//! The interactive session of one 2D sketch tool. Viewport picks, panel edits, and command line
//! words all fill the same [`SketchToolRecipe`].

use super::{
    SketchToolKind,
    tool_fields::{ToolPicks, fields_for, picks_for, typed_shape},
    tool_meta::meta_for,
    tool_panel::{build_tool_panel, panel_has_control},
    tool_prompts::next_prompt,
    tool_recipe::{MOUSE_POSITION, ON_CURVE, SketchToolRecipe, TANGENT_ARC, TYPED_LENGTH},
    tool_steps::{has_typed_width, step_fields},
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

    /// Finish when this pick was the last one that the tool needs.
    fn after_pick(&mut self, message: &str) -> ToolStepOutcome {
        self.dim_focused = meta_for(self.kind()).supports_dim_input;
        if self.picks.finishes && self.missing().is_none() {
            return self.on_enter();
        }
        self.proceed(message)
    }

    fn add_point(&mut self, point: String) -> ToolStepOutcome {
        if self.picks.points == 0 {
            return self.reject(format_args!(
                "expected a selected entity, got point {point:?}"
            ));
        }
        if self.recipe.arc {
            return self.add_arc_end(&point);
        }
        let point = self.with_typed_length(point);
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
        if picks < 2 {
            return self.reject(format_args!(
                "expected a line before the tangent arc, got {picks} points"
            ));
        }
        let length = self.recipe.text("primary");
        if !length.is_empty() {
            return self.reject(format_args!(
                "expected no typed length for a tangent arc, got {length:?}"
            ));
        }
        self.recipe.arc = false;
        self.recipe.points.push(format!("{TANGENT_ARC}{point}"));
        self.after_pick("Tangent arc added")
    }

    /// A length that the user typed belongs to the next line of the chain only.
    fn with_typed_length(&mut self, point: String) -> String {
        let length = self.recipe.text("primary").to_owned();
        let next_line = self.kind() == SketchToolKind::Line && !self.recipe.points.is_empty();
        if !next_line || length.is_empty() {
            return point;
        }
        self.recipe.fields.insert("primary".into(), String::new());
        format!("{point}{TYPED_LENGTH}{length}")
    }

    fn add_entity(&mut self, id: &str, role: &str) -> ToolStepOutcome {
        let on_point = role == SKETCH_POINT_ROLE;
        let base_point = on_point && !self.recipe.entities.is_empty();
        let takes_entities = self.picks.entities > 0 || self.kind() == SketchToolKind::Centerline;
        if takes_entities && !(base_point && self.picks.points > 0) {
            self.recipe.entities.push(id.into());
            return self.after_pick("Entity selected");
        }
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
        if id == "sides" && self.kind() == SketchToolKind::Polygon {
            let sides = value.trim().parse::<u32>();
            if !sides.is_ok_and(|sides| (3..=120).contains(&sides)) {
                return self.reject(format_args!(
                    "expected polygon sides as a whole number in 3..=120, got {value:?}"
                ));
            }
        }
        if let Some(options) = unknown_choice(self.kind(), id, &value) {
            return self.reject(format_args!("expected one of {options:?}, got {value:?}"));
        }
        self.dim_focused = meta_for(self.kind()).supports_dim_input;
        self.recipe.fields.insert(id.into(), value);
        self.proceed("Value changed")
    }

    fn set_toggle(&mut self, id: &str, on: bool) -> ToolStepOutcome {
        match id {
            "construction" => self.recipe.construction = on,
            "circumscribed" => self.recipe.circumscribed = on,
            "center_point" => self.recipe.center_point = on,
            "copy" => self.recipe.copy = on,
            "arc" => self.recipe.arc = on,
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
            "close" => {
                self.recipe.closed = true;
                self.on_enter()
            }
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

/// The values that a list field has, when `value` is not one of them.
fn unknown_choice(kind: SketchToolKind, id: &str, value: &str) -> Option<&'static [&'static str]> {
    let options = fields_for(kind)
        .iter()
        .find(|field| field.id == id)?
        .options;
    (!options.is_empty() && !options.contains(&value)).then_some(options)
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
            ToolPick::Point2D([x, y]) => self.add_point(format!("{MOUSE_POSITION}{x} cm,{y} cm")),
            ToolPick::Point3D(point) => self.reject(format_args!(
                "expected a point on the sketch plane, got 3D point {point:?}"
            )),
            ToolPick::Entity { id, role } => self.add_entity(&id, &role),
        }
    }

    fn on_panel_edit(&mut self, field_id: &str, value: PanelValue) -> ToolStepOutcome {
        let is_field = fields_for(self.kind())
            .iter()
            .any(|field| field.id == field_id);
        if !is_field && !panel_has_control(&self.panel_spec(), field_id) {
            return self.reject(format_args!(
                "expected a field of this tool, got {field_id:?}"
            ));
        }
        match value {
            PanelValue::Selection(ids) if field_id == "entities" => {
                self.recipe.entities = ids;
                self.proceed("Selection changed")
            }
            PanelValue::Expression(raw) | PanelValue::Text(raw) | PanelValue::Choice(raw)
                if field_id != "entities" =>
            {
                self.set_field(field_id, raw)
            }
            PanelValue::Toggle(on) => self.set_toggle(field_id, on),
            other => self.reject(format_args!("field {field_id:?} does not accept {other:?}")),
        }
    }

    fn on_command_token(&mut self, token: &CommandToken) -> ToolStepOutcome {
        match token {
            CommandToken::Coord(coord) => self.type_point(coord),
            CommandToken::Value(value) => self.type_value(*value),
            CommandToken::Keyword(word) => self.type_word(word),
        }
    }

    fn on_enter(&mut self) -> ToolStepOutcome {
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
        // Escape ends a line chain; the lines that the user drew stay.
        if self.kind() == SketchToolKind::Line && self.missing().is_none() {
            return self.on_enter();
        }
        ToolStepOutcome::Cancelled {
            message: format!("Cancelled {}", meta_for(self.kind()).label),
        }
    }
}

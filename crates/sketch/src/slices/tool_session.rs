// SPDX-License-Identifier: GPL-2.0-only
//! Stateful headless `InteractiveTool` for all 45 2D sketch tools with strict control validation,
//! minimum pick enforcement, keyword validation, and live `dimension_input_focused()` signaling.

use super::{
    SketchToolKind,
    tool_meta::meta_for,
    tool_panel::{ToolPanelState, build_tool_panel, panel_has_control},
};
use oblikovati_command_core::{
    CommandCoord, CommandToken, InteractiveTool, PanelValue, PropertyPanelSpec, ToolLaunchMode,
    ToolPick, ToolStepOutcome,
};

/// Active headless tool session for one [`SketchToolKind`].
pub(crate) struct SketchInteractiveTool {
    kind: SketchToolKind,
    mode: ToolLaunchMode,
    picks: Vec<[f64; 2]>,
    panel: ToolPanelState,
    dim_focused: bool,
    tangent_arc_mode: bool,
}

impl SketchInteractiveTool {
    pub(crate) fn new(kind: SketchToolKind, mode: ToolLaunchMode) -> Self {
        Self {
            kind,
            mode,
            picks: Vec::new(),
            panel: ToolPanelState::for_kind(kind),
            dim_focused: false,
            tangent_arc_mode: false,
        }
    }

    fn total_picks(&self) -> usize {
        self.picks.len() + self.panel.selected_count
    }

    fn update_dim_focus(&mut self) {
        let supports = meta_for(self.kind).supports_dim_input;
        self.dim_focused = supports && self.total_picks() > 0;
    }

    fn apply_panel_value(&mut self, field_id: &str, value: PanelValue) -> ToolStepOutcome {
        if !panel_has_control(&self.panel_spec(), field_id) {
            return ToolStepOutcome::Rejected {
                reason: format!("field {field_id} is not declared on {}", self.command_id()),
            };
        }
        self.apply_declared_field(field_id, value)
    }

    fn apply_declared_field(&mut self, field_id: &str, value: PanelValue) -> ToolStepOutcome {
        match (field_id, value) {
            ("primary", PanelValue::Expression(e)) => self.set_primary_expr(e),
            ("secondary", PanelValue::Expression(e)) => self.set_secondary(e),
            ("text", PanelValue::Text(t)) => self.set_text(t),
            ("sides", PanelValue::Text(raw)) => self.set_sides(&raw),
            ("construction", PanelValue::Toggle(flag)) => self.set_construction(flag),
            ("entities", PanelValue::Selection(ids)) => self.set_selection(ids.len()),
            _ => ToolStepOutcome::Rejected {
                reason: format!("invalid value type for panel field {field_id}"),
            },
        }
    }

    fn set_primary_expr(&mut self, expr: String) -> ToolStepOutcome {
        self.panel.primary_expr = expr;
        self.dim_focused = meta_for(self.kind).supports_dim_input;
        self.continue_msg("Updated primary dimension")
    }

    fn set_secondary(&mut self, expr: String) -> ToolStepOutcome {
        self.panel.secondary_expr = expr;
        self.continue_msg("Updated secondary dimension")
    }

    fn set_text(&mut self, text: String) -> ToolStepOutcome {
        self.panel.text_value = text;
        self.continue_msg("Updated text field")
    }

    fn set_construction(&mut self, flag: bool) -> ToolStepOutcome {
        self.panel.construction = flag;
        self.continue_msg("Updated construction mode")
    }

    fn set_selection(&mut self, count: usize) -> ToolStepOutcome {
        self.panel.selected_count = count;
        self.continue_msg("Updated sketch entity selection")
    }

    fn set_sides(&mut self, raw: &str) -> ToolStepOutcome {
        match raw.trim().parse::<u32>() {
            Ok(n) if (3..=120).contains(&n) => {
                self.panel.sides = n;
                self.continue_msg("Updated polygon sides")
            }
            _ => ToolStepOutcome::Rejected {
                reason: "polygon sides must be an integer in 3..=120".into(),
            },
        }
    }

    fn continue_msg(&self, msg: &str) -> ToolStepOutcome {
        ToolStepOutcome::Continue {
            prompt: meta_for(self.kind).prompt.into(),
            message: Some(msg.into()),
        }
    }

    fn resolve_coord(&self, coord: &CommandCoord) -> [f64; 2] {
        if coord.relative {
            let base = self.picks.last().copied().unwrap_or([0.0, 0.0]);
            [base[0] + coord.x, base[1] + coord.y]
        } else {
            [coord.x, coord.y]
        }
    }

    fn handle_keyword(&mut self, word: &str) -> ToolStepOutcome {
        if word.eq_ignore_ascii_case("ARC") && self.kind == SketchToolKind::Line {
            self.tangent_arc_mode = !self.tangent_arc_mode;
            return self.continue_msg("Toggled tangent-arc sub-mode");
        }
        if word.eq_ignore_ascii_case("DONE") || word.eq_ignore_ascii_case("CLOSE") {
            return self.on_enter();
        }
        let allowed = meta_for(self.kind)
            .options
            .iter()
            .any(|opt| opt.eq_ignore_ascii_case(word));
        if !allowed {
            return ToolStepOutcome::Rejected {
                reason: format!("unknown option {word:?} for {}", self.command_id()),
            };
        }
        self.continue_msg(&format!("Selected option {word}"))
    }
}

impl InteractiveTool for SketchInteractiveTool {
    fn command_id(&self) -> &str {
        meta_for(self.kind).command_id
    }

    fn prompt(&self) -> &str {
        meta_for(self.kind).prompt
    }

    fn options(&self) -> &[&str] {
        meta_for(self.kind).options
    }

    fn panel_spec(&self) -> PropertyPanelSpec {
        build_tool_panel(self.kind, &self.panel)
    }

    fn dimension_input_focused(&self) -> bool {
        self.dim_focused
    }

    fn on_viewport_pick(&mut self, pick: ToolPick) -> ToolStepOutcome {
        match pick {
            ToolPick::Point2D(pt) => {
                self.picks.push(pt);
                self.update_dim_focus();
                self.continue_msg("Recorded sketch pick")
            }
            ToolPick::Point3D(pt) => {
                self.picks.push([pt[0], pt[1]]);
                self.update_dim_focus();
                self.continue_msg("Projected 3D pick onto sketch plane")
            }
            ToolPick::Entity { .. } => {
                self.panel.selected_count += 1;
                self.update_dim_focus();
                self.continue_msg("Selected sketch entity")
            }
        }
    }

    fn on_panel_edit(&mut self, field_id: &str, value: PanelValue) -> ToolStepOutcome {
        self.apply_panel_value(field_id, value)
    }

    fn on_command_token(&mut self, token: &CommandToken) -> ToolStepOutcome {
        match token {
            CommandToken::Coord(c) => {
                self.on_viewport_pick(ToolPick::Point2D(self.resolve_coord(c)))
            }
            CommandToken::Value(v) if *v > 0.0 && v.is_finite() => {
                self.set_primary_expr(format!("{v} mm"))
            }
            CommandToken::Value(_) => ToolStepOutcome::Rejected {
                reason: "dimension value must be finite and positive".into(),
            },
            CommandToken::Keyword(word) => self.handle_keyword(word),
        }
    }

    fn on_enter(&mut self) -> ToolStepOutcome {
        let meta = meta_for(self.kind);
        if let Some(reason) = self.enter_rejection(meta.command_id, meta.min_picks) {
            return ToolStepOutcome::Rejected { reason };
        }
        self.dim_focused = false;
        let verb = match self.mode {
            ToolLaunchMode::Create => "Created",
            ToolLaunchMode::Edit { .. } => "Updated",
        };
        ToolStepOutcome::Committed {
            message: format!("{verb} {}", meta.label),
        }
    }

    fn on_escape(&mut self) -> ToolStepOutcome {
        self.dim_focused = false;
        ToolStepOutcome::Cancelled {
            message: format!("Cancelled {}", meta_for(self.kind).label),
        }
    }
}

impl SketchInteractiveTool {
    fn enter_rejection(&self, command_id: &str, min_picks: usize) -> Option<String> {
        if self.total_picks() < min_picks {
            return Some(format!(
                "{command_id} requires at least {min_picks} pick(s)"
            ));
        }
        (!self.panel_spec().is_valid())
            .then(|| "complete required sketch inputs before committing".into())
    }
}

// SPDX-License-Identifier: GPL-2.0-only
//! Stateful headless `InteractiveTool` for all 27 2D sketch tools, including live
//! `dimension_input_focused()` signaling for `KeyboardRouter` precedence.

use super::{
    SketchToolKind,
    tool_meta::meta_for,
    tool_panel::{ToolPanelState, build_tool_panel},
};
use oblikovati_command_core::{
    CommandToken, InteractiveTool, PanelValue, PropertyPanelSpec, ToolLaunchMode, ToolPick,
    ToolStepOutcome,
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

    fn update_dim_focus(&mut self) {
        let supports = meta_for(self.kind).supports_dim_input;
        self.dim_focused = supports && !self.picks.is_empty();
    }

    fn apply_panel_value(&mut self, field_id: &str, value: PanelValue) -> ToolStepOutcome {
        match (field_id, value) {
            ("primary", PanelValue::Expression(e)) => self.set_primary_expr(e),
            ("secondary", PanelValue::Expression(e)) => self.set_secondary(e),
            ("text", PanelValue::Text(t)) => self.set_text(t),
            ("sides", PanelValue::Text(raw)) => self.set_sides(&raw),
            ("construction", PanelValue::Toggle(flag)) => self.set_construction(flag),
            ("entities", PanelValue::Selection(ids)) => self.set_selection(ids.len()),
            _ => ToolStepOutcome::Rejected {
                reason: format!("unsupported field {field_id}"),
            },
        }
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

    fn set_primary_expr(&mut self, expr: String) -> ToolStepOutcome {
        self.panel.primary_expr = expr;
        self.dim_focused = meta_for(self.kind).supports_dim_input;
        self.continue_msg("Updated primary dimension")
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
        let spec = self.panel_spec();
        if !spec.is_valid() {
            return ToolStepOutcome::Rejected {
                reason: "complete required sketch inputs before committing".into(),
            };
        }
        self.dim_focused = false;
        let verb = match self.mode {
            ToolLaunchMode::Create => "Created",
            ToolLaunchMode::Edit { .. } => "Updated",
        };
        ToolStepOutcome::Committed {
            message: format!("{verb} {}", meta_for(self.kind).label),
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
    fn resolve_coord(&self, coord: &oblikovati_command_core::CommandCoord) -> [f64; 2] {
        if coord.relative {
            let base = self.picks.last().copied().unwrap_or([0.0, 0.0]);
            [base[0] + coord.x, base[1] + coord.y]
        } else {
            [coord.x, coord.y]
        }
    }

    fn handle_keyword(&mut self, word: &str) -> ToolStepOutcome {
        let upper = word.to_ascii_uppercase();
        if upper == "ARC" && self.kind == SketchToolKind::Line {
            self.tangent_arc_mode = !self.tangent_arc_mode;
            return self.continue_msg("Toggled tangent-arc sub-mode");
        }
        if upper == "DONE" || upper == "CLOSE" {
            return self.on_enter();
        }
        self.panel.text_value = word.to_owned();
        self.continue_msg(&format!("Accepted option {word}"))
    }
}

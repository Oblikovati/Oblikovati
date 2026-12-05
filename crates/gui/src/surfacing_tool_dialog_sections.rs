// SPDX-License-Identifier: GPL-2.0-only
//! Progressive-disclosure sections (`Input Geometry`, `Standard`, `Class-A Structure & Crown`,
//! `Live Diagnostics`) and footer controls for `SurfacingPropertiesPanel` (#4248, #4251, #4261).

use crate::{
    GuiAdvancedSurfacingAction, GuiCommandState, GuiShellAction, GuiSurfacingToolKind,
    SurfacingOptionField, SurfacingOptionWidget, tool_option_schema,
};
use imgui::{TreeNodeFlags, Ui};
use std::collections::BTreeMap;

/// Progressive-disclosure section assignment for a surfacing tool parameter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SurfacingFieldGroup {
    Standard,
    ClassAStructure,
}

/// Classify a surfacing parameter key into `Standard` or `Class-A Structure & Crown`.
pub fn field_group(key: &str) -> SurfacingFieldGroup {
    match key {
        "explicit_control"
        | "crown_mode"
        | "crown"
        | "crown_flip"
        | "crown_shape"
        | "crown_position"
        | "rebuild"
        | "rebuild_spans"
        | "flow_control_start"
        | "flow_control_end"
        | "topology"
        | "min_span"
        | "u_degree"
        | "v_degree"
        | "u_spans"
        | "v_spans"
        | "degree"
        | "knot_spacing"
        | "progressive_degree"
        | "spans"
        | "non_rational"
        | "max_deviation"
        | "form_factor"
        | "u_samples"
        | "flip_normal_a"
        | "flip_normal_b"
        | "lock_boundary"
        | "smooth_u"
        | "smooth_v"
        | "edge_influence"
        | "range_min"
        | "range_max"
        | "lattice_u"
        | "lattice_v"
        | "lattice_w" => SurfacingFieldGroup::ClassAStructure,
        _ => SurfacingFieldGroup::Standard,
    }
}

/// Draw the `Input Geometry` collapsible section with focusable selector slots, clear `×`,
/// and type-filtered document picks (strict pick gating).
pub(super) fn draw_inputs_section(
    ui: &Ui,
    state: &GuiCommandState,
    active_slot: &mut usize,
    actions: &mut Vec<GuiShellAction>,
) {
    if !ui
        .collapsing_header("Input Geometry", TreeNodeFlags::DEFAULT_OPEN)
    {
        return;
    }
    let surf = &state.advanced_surfacing;
    let slot_count = surf.active_tool_required_picks.max(1);
    if *active_slot >= slot_count {
        *active_slot = 0;
    }
    let picked_count = surf.active_tool_picked_labels.len();
    let active_focus = picked_count.min(slot_count.saturating_sub(1));
    let pick_summary = if surf.active_tool_max_picks.is_none() {
        format!(
            "Picked: {} (min {}) {}",
            picked_count, surf.active_tool_required_picks, surf.active_tool_required_label
        )
    } else {
        format!(
            "Picked: {} / {} {}",
            picked_count, surf.active_tool_required_picks, surf.active_tool_required_label
        )
    };
    ui.text(pick_summary);
    if picked_count > 0 {
        ui.same_line();
        if ui.small_button("×##surfacing-clear-picks") {
            actions.push(GuiShellAction::AdvancedSurfacing(
                GuiAdvancedSurfacingAction::ClearSurfacingPicks,
            ));
        }
    }
    for slot_idx in 0..slot_count {
        let filled = surf.active_tool_picked_labels.get(slot_idx);
        let focused = *active_slot == slot_idx || (filled.is_none() && slot_idx == active_focus);
        let prefix = if focused { ">" } else { " " };
        let value = filled.map_or("(pick in viewport or list)", String::as_str);
        let row_label = format!(
            "{prefix} Slot {}: {value}##surfacing-slot-{slot_idx}",
            slot_idx + 1
        );
        if ui.selectable_config(&row_label).selected(focused).build() {
            *active_slot = slot_idx;
        }
    }
    for (idx, label) in surf
        .active_tool_picked_labels
        .iter()
        .enumerate()
        .skip(slot_count)
    {
        ui.bullet_text(format!("{}. {label}", idx + 1));
    }
    if surf.available_pick_candidates.is_empty() {
        ui.text_disabled("No matching geometry in document.");
    } else {
        let at_cap = surf
            .active_tool_max_picks
            .is_some_and(|max| picked_count >= max);
        ui.text_disabled(if at_cap {
            "Document geometry (pick limit reached):"
        } else {
            "Document geometry:"
        });
        let _cap_disabled = ui.begin_disabled(at_cap);
        for (key, display) in &surf.available_pick_candidates {
            let btn = format!("+ {display}##surfacing-pick-{key}");
            if ui.small_button(&btn) {
                actions.push(GuiShellAction::AdvancedSurfacing(
                    GuiAdvancedSurfacingAction::AddSurfacingPickCandidate(key.clone()),
                ));
            }
        }
    }
}

/// Draw the `Standard` and `Class-A Structure & Crown` collapsible sections with
/// parametric `ScalarParameter` expression support.
pub(super) fn draw_grouped_params(
    ui: &Ui,
    fields: &[SurfacingOptionField],
    params: &BTreeMap<String, f64>,
    expressions: &BTreeMap<String, String>,
    expr_drafts: &mut BTreeMap<String, String>,
    actions: &mut Vec<GuiShellAction>,
) {
    let standard: Vec<SurfacingOptionField> = fields
        .iter()
        .copied()
        .filter(|f| field_group(f.key) == SurfacingFieldGroup::Standard)
        .collect();
    let class_a: Vec<SurfacingOptionField> = fields
        .iter()
        .copied()
        .filter(|f| field_group(f.key) == SurfacingFieldGroup::ClassAStructure)
        .collect();

    if !standard.is_empty() && ui.collapsing_header("Standard", TreeNodeFlags::DEFAULT_OPEN) {
        draw_field_list(ui, &standard, params, expressions, expr_drafts, actions);
    }
    if !class_a.is_empty() {
        let flags = if standard.is_empty() {
            TreeNodeFlags::DEFAULT_OPEN
        } else {
            TreeNodeFlags::empty()
        };
        if ui.collapsing_header("Class-A Structure & Crown", flags) {
            draw_field_list(ui, &class_a, params, expressions, expr_drafts, actions);
        }
    }
}

fn draw_field_list(
    ui: &Ui,
    fields: &[SurfacingOptionField],
    params: &BTreeMap<String, f64>,
    expressions: &BTreeMap<String, String>,
    expr_drafts: &mut BTreeMap<String, String>,
    actions: &mut Vec<GuiShellAction>,
) {
    for field in fields {
        let current = params
            .get(field.key)
            .copied()
            .unwrap_or(field.default_value);
        let label = format!("{}##surfacing-param-{}", field.label, field.key);
        match field.widget {
            SurfacingOptionWidget::Dropdown(options) => {
                if options.is_empty() {
                    continue;
                }
                let mut selected =
                    (current.round().max(0.0) as usize).min(options.len().saturating_sub(1));
                if ui.combo_simple_string(&label, &mut selected, options) {
                    actions.push(GuiShellAction::AdvancedSurfacing(
                        GuiAdvancedSurfacingAction::SetSurfacingToolParam {
                            key: field.key.into(),
                            value: selected as f64,
                        },
                    ));
                }
            }
            SurfacingOptionWidget::Checkbox => {
                let mut checked = current.round() != 0.0;
                if ui.checkbox(&label, &mut checked) {
                    actions.push(GuiShellAction::AdvancedSurfacing(
                        GuiAdvancedSurfacingAction::SetSurfacingToolParam {
                            key: field.key.into(),
                            value: if checked { 1.0 } else { 0.0 },
                        },
                    ));
                }
            }
            SurfacingOptionWidget::Integer { min, max } => {
                let mut value = (current.round() as i32).clamp(min, max);
                if ui.input_scalar(&label, &mut value).step(1).build() {
                    actions.push(GuiShellAction::AdvancedSurfacing(
                        GuiAdvancedSurfacingAction::SetSurfacingToolParam {
                            key: field.key.into(),
                            value: f64::from(value.clamp(min, max)),
                        },
                    ));
                }
            }
            SurfacingOptionWidget::Float { step, min, max } => {
                let mut value = current;
                if ui
                    .input_scalar(&label, &mut value)
                    .step(step)
                    .display_format("%.3f")
                    .build()
                    && value.is_finite()
                {
                    if let Some(lo) = min {
                        value = value.max(lo);
                    }
                    if let Some(hi) = max {
                        value = value.min(hi);
                    }
                    actions.push(GuiShellAction::AdvancedSurfacing(
                        GuiAdvancedSurfacingAction::SetSurfacingToolParam {
                            key: field.key.into(),
                            value,
                        },
                    ));
                }
                draw_param_expression_input(ui, field.key, expressions, expr_drafts, actions);
            }
        }
    }
}

fn draw_param_expression_input(
    ui: &Ui,
    key: &str,
    expressions: &BTreeMap<String, String>,
    expr_drafts: &mut BTreeMap<String, String>,
    actions: &mut Vec<GuiShellAction>,
) {
    let draft = expr_drafts
        .entry(key.to_string())
        .or_insert_with(|| expressions.get(key).cloned().unwrap_or_default());
    if !ui.is_any_item_active()
        && let Some(stored) = expressions.get(key)
        && draft != stored
    {
        *draft = stored.clone();
    }
    let expr_label = format!("fx##surfacing-expr-{key}");
    let _width = ui.push_item_width(140.0);
    let submitted = ui
        .input_text(&expr_label, draft)
        .hint("expression (e.g. d0 / 2)")
        .enter_returns_true(true)
        .build();
    drop(_width);
    if submitted {
        actions.push(GuiShellAction::AdvancedSurfacing(
            GuiAdvancedSurfacingAction::SetSurfacingParamExpression {
                key: key.to_string(),
                expression: draft.trim().to_string(),
            },
        ));
    }
}

/// Draw the `Live Diagnostics` collapsible section (CVs/Hulls toggles + active surface readout).
pub(super) fn draw_diagnostics_section(
    ui: &Ui,
    state: &GuiCommandState,
    actions: &mut Vec<GuiShellAction>,
) {
    if !ui.collapsing_header("Live Diagnostics", TreeNodeFlags::empty()) {
        return;
    }
    let surf = &state.advanced_surfacing;
    let mut show_cvs = surf.show_cvs;
    if ui.checkbox("Preview CVs##surfacing-prop-cvs", &mut show_cvs) {
        actions.push(GuiShellAction::AdvancedSurfacing(
            GuiAdvancedSurfacingAction::ToggleCvDisplay,
        ));
    }
    ui.same_line();
    let mut show_hulls = surf.show_hulls;
    if ui.checkbox("Hulls##surfacing-prop-hulls", &mut show_hulls) {
        actions.push(GuiShellAction::AdvancedSurfacing(
            GuiAdvancedSurfacingAction::ToggleHullDisplay,
        ));
    }
    ui.same_line();
    let mut show_comb = surf.show_curvature_comb;
    if ui.checkbox("Comb##surfacing-prop-comb", &mut show_comb) {
        actions.push(GuiShellAction::AdvancedSurfacing(
            GuiAdvancedSurfacingAction::ToggleCurvatureComb,
        ));
    }
    if let Some(info) = surf.active_surface_info.as_ref() {
        ui.text_disabled(format!(
            "Deg {}x{} | Spans {}x{} | Patches {}",
            info.u_degree, info.v_degree, info.u_spans, info.v_spans, info.patch_count
        ));
    } else {
        ui.text_disabled("Deg — | Spans —");
    }
}

/// Draw unified Properties footer: `OK`, `+ Apply & New`, `Cancel`, `Reset`.
pub(super) fn draw_footer_buttons(
    ui: &Ui,
    state: &GuiCommandState,
    kind: GuiSurfacingToolKind,
    expr_drafts: &mut BTreeMap<String, String>,
    actions: &mut Vec<GuiShellAction>,
) {
    let accept_action =
        GuiShellAction::AdvancedSurfacing(GuiAdvancedSurfacingAction::AcceptSurfacingTool);
    let apply_new_action =
        GuiShellAction::AdvancedSurfacing(GuiAdvancedSurfacingAction::ApplyAndNewSurfacingTool);
    let cancel_action =
        GuiShellAction::AdvancedSurfacing(GuiAdvancedSurfacingAction::CancelSurfacingTool);
    let accept_enabled =
        accept_action.enabled(state) && state.advanced_surfacing.active_tool_can_accept;

    let _ok_disabled = ui.begin_disabled(!accept_enabled);
    if ui.button("OK##surfacing-ok") {
        actions.push(accept_action);
    }
    ui.same_line();
    if ui.button("+ Apply & New##surfacing-apply-new") {
        actions.push(apply_new_action);
    }
    drop(_ok_disabled);
    ui.same_line();
    let _cancel_disabled = ui.begin_disabled(!cancel_action.enabled(state));
    if ui.button("Cancel##surfacing-cancel") {
        actions.push(cancel_action);
    }
    drop(_cancel_disabled);
    ui.same_line();
    if ui.button("Reset##surfacing-reset-params") {
        expr_drafts.clear();
        for field in tool_option_schema(kind) {
            actions.push(GuiShellAction::AdvancedSurfacing(
                GuiAdvancedSurfacingAction::SetSurfacingToolParam {
                    key: field.key.into(),
                    value: field.default_value,
                },
            ));
            actions.push(GuiShellAction::AdvancedSurfacing(
                GuiAdvancedSurfacingAction::SetSurfacingParamExpression {
                    key: field.key.into(),
                    expression: String::new(),
                },
            ));
        }
    }
}

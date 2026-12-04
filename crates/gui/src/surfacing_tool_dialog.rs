// SPDX-License-Identifier: GPL-2.0-only
//! Floating Class-A Surfacing Tool Option Window, command prompts, and 6-primitive selector (N3/N8).

use crate::{
    GuiAdvancedSurfacingAction, GuiAuthoringContext, GuiCommandState, GuiShellAction,
    GuiSurfacingToolKind,
};
use imgui::Ui;

#[path = "surfacing_option_schema.rs"]
mod option_schema;
pub use option_schema::{
    SurfacingOptionField, SurfacingOptionWidget, tool_option_field_labels,
    tool_option_field_labels_for_params, tool_option_fields, tool_option_fields_for_params,
    tool_option_schema, tool_requires_picks,
};

const DIALOG_WIDTH: f32 = 320.0;
const WINDOW_ID_SUFFIX: &str = "###surfacing-tool-options";

/// The 6 Alias NURBS surface primitive kinds exposed on Advanced Surfaces > Surface (N3, #4251).
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum GuiSurfacePrimitiveKind {
    #[default]
    Plane = 0,
    Cylinder = 1,
    Sphere = 2,
    Cone = 3,
    Torus = 4,
    Cube = 5,
}

impl GuiSurfacePrimitiveKind {
    /// All 6 Alias NURBS primitives in canonical `primitive_kind` index order (`0..=5`).
    pub const ALL: [Self; 6] = [
        Self::Plane,
        Self::Cylinder,
        Self::Sphere,
        Self::Cone,
        Self::Torus,
        Self::Cube,
    ];

    /// Visible ribbon and option-window label for this primitive kind.
    pub fn label(self) -> &'static str {
        match self {
            Self::Plane => "Plane",
            Self::Cylinder => "Cylinder",
            Self::Sphere => "Sphere",
            Self::Cone => "Cone",
            Self::Torus => "Torus",
            Self::Cube => "Cube",
        }
    }

    /// Numeric `primitive_kind` parameter index (`0..=5`) expected by the surfacing tool session.
    pub fn index(self) -> usize {
        self as usize
    }

    /// Resolve a `primitive_kind` parameter index (`0..=5`) to its typed primitive variant.
    pub fn from_index(index: usize) -> Option<Self> {
        Self::ALL.get(index).copied()
    }
}

/// Floating option-window title for an active Class-A surfacing tool (N8).
pub(crate) fn window_title(kind: GuiSurfacingToolKind) -> &'static str {
    match kind {
        GuiSurfacingToolKind::Skin => "Skin Control",
        GuiSurfacingToolKind::Rail => "Rail Surface Options",
        GuiSurfacingToolKind::Square => "Square Surface Options",
        GuiSurfacingToolKind::SurfaceRevolve => "Surface Revolve Options",
        GuiSurfacingToolKind::SurfacePrimitive => "Surface Primitive Options",
        GuiSurfacingToolKind::SurfaceFillet => "Surface Fillet Options",
        GuiSurfacingToolKind::TrimSurface => "Trim Surface Options",
        GuiSurfacingToolKind::UntrimSurface => "Untrim Surface Options",
        GuiSurfacingToolKind::ExtendSurface => "Extend Surface Options",
        GuiSurfacingToolKind::AlignSurface => "Align Surface Options",
        GuiSurfacingToolKind::RebuildSurface => "Rebuild Surface Options",
        GuiSurfacingToolKind::FairSurface => "Fair Surface Options",
        GuiSurfacingToolKind::SubdSurface => "SubD Surface Options",
        GuiSurfacingToolKind::CvCurve => "CV Curve Options",
        GuiSurfacingToolKind::EditPointCurve => "Edit-Point Curve Options",
        GuiSurfacingToolKind::BlendCurve => "Blend Curve Options",
        GuiSurfacingToolKind::KeypointCurve => "Keypoint Curve Options",
        GuiSurfacingToolKind::CurveFillet => "Curve Fillet Options",
        GuiSurfacingToolKind::ReverseCurve => "Reverse Curve Options",
        GuiSurfacingToolKind::RebuildCurve => "Rebuild Curve Options",
        GuiSurfacingToolKind::FairCurve => "Fair Curve Options",
        GuiSurfacingToolKind::PlanarizeCurve => "Planarize Curve Options",
        GuiSurfacingToolKind::ProjectCos => "Project COS Options",
        GuiSurfacingToolKind::OffsetCurve => "Offset Curve Options",
        GuiSurfacingToolKind::LatticeFfd => "Lattice FFD Options",
        GuiSurfacingToolKind::BendDeform => "Bend Options",
        GuiSurfacingToolKind::TwistDeform => "Twist Options",
        GuiSurfacingToolKind::TaperDeform => "Taper Options",
        GuiSurfacingToolKind::StretchDeform => "Stretch Options",
        GuiSurfacingToolKind::NurbsToMesh => "NURBS to Mesh Options",
        GuiSurfacingToolKind::MeshSmooth => "Mesh Smooth Options",
        GuiSurfacingToolKind::MeshReduce => "Mesh Reduce Options",
        GuiSurfacingToolKind::MeshHoleFill => "Mesh Hole Fill Options",
        GuiSurfacingToolKind::MeshOffset => "Mesh Offset Options",
        GuiSurfacingToolKind::FitNurbsFromMesh => "Fit NURBS from Mesh Options",
    }
}

/// Interactive Alias-style command prompt for an active Class-A surfacing tool (N8).
pub(crate) fn command_prompt(kind: GuiSurfacingToolKind) -> &'static str {
    match kind {
        GuiSurfacingToolKind::Skin => "Select curve or curve set.",
        GuiSurfacingToolKind::Rail => "Select generation curve, then rail curve(s).",
        GuiSurfacingToolKind::Square => "Select four boundary curves.",
        GuiSurfacingToolKind::SurfaceRevolve => "Select profile curve and revolution axis.",
        GuiSurfacingToolKind::SurfacePrimitive => {
            "Choose primitive kind and dimensions, then click Accept (Go)."
        }
        GuiSurfacingToolKind::SurfaceFillet => "Pick two surfaces to fillet.",
        GuiSurfacingToolKind::TrimSurface => "Select surface to trim and trimming curve.",
        GuiSurfacingToolKind::UntrimSurface => "Select trimmed surface face to untrim.",
        GuiSurfacingToolKind::ExtendSurface => "Select surface edge to extend.",
        GuiSurfacingToolKind::AlignSurface => "Select slave edge, then master surface edge.",
        GuiSurfacingToolKind::RebuildSurface => "Select surface to rebuild.",
        GuiSurfacingToolKind::FairSurface => "Select surface to fair.",
        GuiSurfacingToolKind::SubdSurface => "Adjust SubD cage dimensions and subdivision level.",
        GuiSurfacingToolKind::CvCurve => "Place control vertices or adjust curve options.",
        GuiSurfacingToolKind::EditPointCurve => "Place edit points or adjust curve options.",
        GuiSurfacingToolKind::BlendCurve => "Select two curves to blend.",
        GuiSurfacingToolKind::KeypointCurve => "Select keypoint curve type and dimensions.",
        GuiSurfacingToolKind::CurveFillet => "Select two curves to fillet.",
        GuiSurfacingToolKind::ReverseCurve => "Select curve to reverse direction.",
        GuiSurfacingToolKind::RebuildCurve => "Select curve to rebuild.",
        GuiSurfacingToolKind::FairCurve => "Select curve to fair.",
        GuiSurfacingToolKind::PlanarizeCurve => "Select curve to planarize.",
        GuiSurfacingToolKind::ProjectCos => "Select curve and target surface for curve-on-surface.",
        GuiSurfacingToolKind::OffsetCurve => "Select curve to offset.",
        GuiSurfacingToolKind::LatticeFfd => "Select geometry to deform with lattice FFD.",
        GuiSurfacingToolKind::BendDeform => "Select geometry to bend.",
        GuiSurfacingToolKind::TwistDeform => "Select geometry to twist.",
        GuiSurfacingToolKind::TaperDeform => "Select geometry to taper.",
        GuiSurfacingToolKind::StretchDeform => "Select geometry to stretch.",
        GuiSurfacingToolKind::NurbsToMesh => "Select surface to tessellate into a mesh.",
        GuiSurfacingToolKind::MeshSmooth => "Select mesh to smooth.",
        GuiSurfacingToolKind::MeshReduce => "Select mesh to reduce.",
        GuiSurfacingToolKind::MeshHoleFill => "Select mesh boundary hole to fill.",
        GuiSurfacingToolKind::MeshOffset => "Select mesh to offset.",
        GuiSurfacingToolKind::FitNurbsFromMesh => "Select mesh to fit NURBS surface.",
    }
}

/// Active surfacing command prompt for the workspace status bar, if any.
pub(crate) fn status_prompt(state: &GuiCommandState) -> Option<&'static str> {
    state
        .advanced_surfacing
        .active_surfacing_tool
        .map(command_prompt)
}

/// Draw the floating Surfacing Tool Option Window whenever a Class-A surfacing tool is active.
pub(crate) fn panel(
    ui: &Ui,
    state: &GuiCommandState,
    area: crate::application::document_creation::workspaces::WorkspaceArea,
    actions: &mut Vec<GuiShellAction>,
) {
    let Some(kind) = state.advanced_surfacing.active_surfacing_tool else {
        return;
    };
    if state.document.is_none() || state.authoring == GuiAuthoringContext::Sketch {
        return;
    }
    let params = &state.advanced_surfacing.active_tool_params;
    let pick_mode = state.advanced_surfacing.active_tool_pick_mode;
    let visible_fields = tool_option_fields_for_params(kind, pick_mode, params);
    let show_inputs = should_show_inputs_section(state);
    let title = format!("{}{WINDOW_ID_SUFFIX}", window_title(kind));
    let height = estimated_height(ui, state, visible_fields.len(), show_inputs);
    crate::widget_abi::fit_viewport_properties(ui, &title, area, [DIALOG_WIDTH, height]);
    let _border = crate::theme::property_window_border(ui);
    let mut open = true;
    ui.window(&title)
        .opened(&mut open)
        .collapsible(false)
        .flags(imgui::WindowFlags::NO_DOCKING)
        .build(|| {
            crate::theme::floating_property_shadow(ui);
            ui.text_wrapped(command_prompt(kind));
            if show_inputs {
                ui.separator();
                draw_inputs_section(ui, state, actions);
            }
            ui.separator();
            draw_param_controls(ui, &visible_fields, params, actions);
            ui.separator();
            draw_footer_buttons(ui, state, kind, actions);
        });
    let escape_cancel = !ui.is_any_item_active() && ui.is_key_pressed_no_repeat(imgui::Key::Escape);
    if !open || escape_cancel {
        actions.push(GuiShellAction::AdvancedSurfacing(
            GuiAdvancedSurfacingAction::CancelSurfacingTool,
        ));
    }
}

fn should_show_inputs_section(state: &GuiCommandState) -> bool {
    let surf = &state.advanced_surfacing;
    surf.active_tool_required_picks > 0
        && (surf.active_tool_pick_mode || !surf.available_pick_candidates.is_empty())
}

fn estimated_height(
    ui: &Ui,
    state: &GuiCommandState,
    param_count: usize,
    show_inputs: bool,
) -> f32 {
    let row = ui.frame_height_with_spacing();
    let input_rows = if show_inputs {
        let surf = &state.advanced_surfacing;
        3 + surf.active_tool_picked_labels.len() + surf.available_pick_candidates.len().max(1)
    } else {
        0
    };
    let base = 112.0 + ((param_count.max(1) + input_rows) as f32) * row;
    base.clamp(160.0, 560.0)
}

fn draw_inputs_section(ui: &Ui, state: &GuiCommandState, actions: &mut Vec<GuiShellAction>) {
    let surf = &state.advanced_surfacing;
    ui.text("Inputs");
    ui.same_line();
    let (toggle_label, next_mode) = if surf.active_tool_pick_mode {
        ("Use Demo Defaults##surfacing-pick-mode", false)
    } else {
        ("Require Picks##surfacing-pick-mode", true)
    };
    if ui.small_button(toggle_label) {
        actions.push(GuiShellAction::AdvancedSurfacing(
            GuiAdvancedSurfacingAction::SetSurfacingPickMode(next_mode),
        ));
    }
    ui.text(format!(
        "Picked: {} / {} {}",
        surf.active_tool_picked_labels.len(),
        surf.active_tool_required_picks,
        surf.active_tool_required_label
    ));
    if !surf.active_tool_picked_labels.is_empty() {
        ui.same_line();
        if ui.small_button("Clear##surfacing-clear-picks") {
            actions.push(GuiShellAction::AdvancedSurfacing(
                GuiAdvancedSurfacingAction::ClearSurfacingPicks,
            ));
        }
        for (idx, label) in surf.active_tool_picked_labels.iter().enumerate() {
            ui.bullet_text(format!("{}. {label}", idx + 1));
        }
    }
    if surf.available_pick_candidates.is_empty() {
        ui.text_disabled("No matching geometry in document.");
    } else {
        let at_cap = surf
            .active_tool_max_picks
            .is_some_and(|max| surf.active_tool_picked_labels.len() >= max);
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

fn draw_param_controls(
    ui: &Ui,
    fields: &[SurfacingOptionField],
    params: &std::collections::BTreeMap<String, f64>,
    actions: &mut Vec<GuiShellAction>,
) {
    if fields.is_empty() {
        ui.text_disabled("No adjustable parameters.");
        return;
    }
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
            }
        }
    }
}

fn draw_footer_buttons(
    ui: &Ui,
    state: &GuiCommandState,
    kind: GuiSurfacingToolKind,
    actions: &mut Vec<GuiShellAction>,
) {
    let accept_action =
        GuiShellAction::AdvancedSurfacing(GuiAdvancedSurfacingAction::AcceptSurfacingTool);
    let cancel_action =
        GuiShellAction::AdvancedSurfacing(GuiAdvancedSurfacingAction::CancelSurfacingTool);
    let accept_enabled =
        accept_action.enabled(state) && state.advanced_surfacing.active_tool_can_accept;
    let _accept_disabled = ui.begin_disabled(!accept_enabled);
    if ui.button("Accept (Go)") {
        actions.push(accept_action);
    }
    drop(_accept_disabled);
    ui.same_line();
    if ui.button("Reset##surfacing-reset-params") {
        for field in tool_option_schema(kind) {
            actions.push(GuiShellAction::AdvancedSurfacing(
                GuiAdvancedSurfacingAction::SetSurfacingToolParam {
                    key: field.key.into(),
                    value: field.default_value,
                },
            ));
        }
    }
    ui.same_line();
    let _cancel_disabled = ui.begin_disabled(!cancel_action.enabled(state));
    if ui.button("Cancel") {
        actions.push(cancel_action);
    }
    drop(_cancel_disabled);
}

#[cfg(test)]
#[path = "surfacing_tool_dialog_tests.rs"]
mod tests;

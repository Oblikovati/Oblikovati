// SPDX-License-Identifier: GPL-2.0-only
//! Floating Class-A Surfacing Tool Option Window, command prompts, and 6-primitive selector (N3/N8).

use crate::{
    GuiAdvancedSurfacingAction, GuiAuthoringContext, GuiCommandState, GuiShellAction,
    GuiSurfacingToolKind,
};
use imgui::Ui;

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
    let title = format!("{}{WINDOW_ID_SUFFIX}", window_title(kind));
    let height = estimated_height(ui, params.len());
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
            ui.separator();
            draw_param_controls(ui, kind, params, actions);
            ui.separator();
            draw_footer_buttons(ui, state, actions);
        });
    if !open {
        actions.push(GuiShellAction::AdvancedSurfacing(
            GuiAdvancedSurfacingAction::CancelSurfacingTool,
        ));
    }
}

fn estimated_height(ui: &Ui, param_count: usize) -> f32 {
    let row = ui.frame_height_with_spacing();
    let base = 112.0 + (param_count.max(1) as f32) * row;
    base.clamp(160.0, 460.0)
}

fn draw_param_controls(
    ui: &Ui,
    kind: GuiSurfacingToolKind,
    params: &std::collections::BTreeMap<String, f64>,
    actions: &mut Vec<GuiShellAction>,
) {
    if params.is_empty() {
        ui.text_disabled("No adjustable parameters.");
        return;
    }
    for (key, &current) in params {
        if kind == GuiSurfacingToolKind::SurfacePrimitive && key == "primitive_kind" {
            draw_primitive_kind_combo(ui, current, actions);
            continue;
        }
        let label = format!("{}##surfacing-param-{key}", humanize_param_key(key));
        if key == "lock_boundary" {
            let mut checked = current.round() != 0.0;
            if ui.checkbox(&label, &mut checked) {
                actions.push(GuiShellAction::AdvancedSurfacing(
                    GuiAdvancedSurfacingAction::SetSurfacingToolParam {
                        key: key.clone(),
                        value: if checked { 1.0 } else { 0.0 },
                    },
                ));
            }
            continue;
        }
        if is_integer_param(key) {
            let mut value = current.round() as i32;
            if ui.input_scalar(&label, &mut value).step(1).build() {
                actions.push(GuiShellAction::AdvancedSurfacing(
                    GuiAdvancedSurfacingAction::SetSurfacingToolParam {
                        key: key.clone(),
                        value: f64::from(value),
                    },
                ));
            }
            continue;
        }
        let mut value = current;
        if ui
            .input_scalar(&label, &mut value)
            .step(0.5)
            .display_format("%.3f")
            .build()
            && value.is_finite()
        {
            actions.push(GuiShellAction::AdvancedSurfacing(
                GuiAdvancedSurfacingAction::SetSurfacingToolParam {
                    key: key.clone(),
                    value,
                },
            ));
        }
    }
}

fn draw_primitive_kind_combo(ui: &Ui, current: f64, actions: &mut Vec<GuiShellAction>) {
    let mut selected =
        (current.round().max(0.0) as usize).min(GuiSurfacePrimitiveKind::ALL.len() - 1);
    let labels: [&str; 6] = GuiSurfacePrimitiveKind::ALL.map(GuiSurfacePrimitiveKind::label);
    if ui.combo_simple_string(
        "Primitive##surfacing-primitive-kind",
        &mut selected,
        &labels,
    ) {
        actions.push(GuiShellAction::AdvancedSurfacing(
            GuiAdvancedSurfacingAction::SetSurfacingToolParam {
                key: "primitive_kind".into(),
                value: selected as f64,
            },
        ));
    }
}

fn draw_footer_buttons(ui: &Ui, state: &GuiCommandState, actions: &mut Vec<GuiShellAction>) {
    let accept_action =
        GuiShellAction::AdvancedSurfacing(GuiAdvancedSurfacingAction::AcceptSurfacingTool);
    let cancel_action =
        GuiShellAction::AdvancedSurfacing(GuiAdvancedSurfacingAction::CancelSurfacingTool);
    let _accept_disabled = ui.begin_disabled(!accept_action.enabled(state));
    if ui.button("Accept (Go)") {
        actions.push(accept_action);
    }
    drop(_accept_disabled);
    ui.same_line();
    let _cancel_disabled = ui.begin_disabled(!cancel_action.enabled(state));
    if ui.button("Cancel") {
        actions.push(cancel_action);
    }
    drop(_cancel_disabled);
}

fn is_integer_param(key: &str) -> bool {
    matches!(
        key,
        "sections"
            | "u_samples"
            | "u_degree"
            | "v_degree"
            | "u_spans"
            | "v_spans"
            | "iterations"
            | "subdiv_levels"
            | "target_triangles"
            | "degree"
            | "continuity"
            | "mode"
            | "face_index"
            | "kind"
            | "primitive_kind"
    )
}

fn humanize_param_key(key: &str) -> String {
    key.split('_')
        .filter(|segment| !segment.is_empty())
        .map(|segment| {
            let mut chars = segment.chars();
            match chars.next() {
                Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
#[path = "surfacing_tool_dialog_tests.rs"]
mod tests;

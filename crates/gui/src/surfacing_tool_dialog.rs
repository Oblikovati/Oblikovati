// SPDX-License-Identifier: GPL-2.0-only
//! Unified Dockable `SurfacingPropertiesPanel`, command prompts, and 6-primitive selector
//! (M49 Unified Surfacing UX, #4248, #4251, #4261).

use crate::dockable_lifecycle::{DockRegistry, DockableState};
use crate::dockable_window::DockableWindow;
use crate::{
    GuiAdvancedSurfacingAction, GuiAuthoringContext, GuiCommandState, GuiShellAction,
    GuiSurfacingToolKind,
};
use imgui::Ui;
use std::collections::BTreeMap;

#[path = "surfacing_option_schema.rs"]
mod option_schema;
pub use option_schema::{
    SurfacingOptionField, SurfacingOptionWidget, tool_option_field_labels,
    tool_option_field_labels_for_params, tool_option_fields, tool_option_fields_for_params,
    tool_option_schema, tool_requires_picks,
};

#[path = "surfacing_curve_coord_input.rs"]
mod curve_coord_input;
#[path = "surfacing_tool_dialog_sections.rs"]
mod sections;
pub use sections::{SurfacingFieldGroup, field_group};

const DIALOG_WIDTH: f32 = 340.0;
const DOCK_TITLE: &str = "Surfacing Properties";
const WINDOW_ID_SUFFIX: &str = "###Surfacing Properties";

/// The 6 Alias NURBS surface primitive kinds exposed on Surface > Create (N3, #4251).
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

    /// Visible ribbon and Properties panel label for this primitive kind.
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

/// Properties panel title for an active Class-A surfacing tool.
pub fn window_title(kind: GuiSurfacingToolKind) -> &'static str {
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
        GuiSurfacingToolKind::EditCvs => "Edit CVs Properties",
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

/// Interactive command prompt for an active Class-A surfacing tool.
pub fn command_prompt(kind: GuiSurfacingToolKind) -> &'static str {
    match kind {
        GuiSurfacingToolKind::Skin => "Select curve or curve set.",
        GuiSurfacingToolKind::Rail => "Select generation curve, then rail curve(s).",
        GuiSurfacingToolKind::Square => "Select four boundary curves.",
        GuiSurfacingToolKind::SurfaceRevolve => "Select profile curve and revolution axis.",
        GuiSurfacingToolKind::SurfacePrimitive => {
            "Choose primitive kind and dimensions, then click OK."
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
        GuiSurfacingToolKind::EditCvs => {
            "Select target surface and adjust UVN control vertex offset."
        }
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

/// Dockable Properties panel for all Class-A surfacing commands (registered in `DockRegistry`).
#[derive(Default)]
pub(crate) struct SurfacingPropertiesPanel {
    open: DockableState,
    active_slot: usize,
    last_tool: Option<GuiSurfacingToolKind>,
    expr_drafts: BTreeMap<String, String>,
    curve_coord_entry: curve_coord_input::CurveCoordinateEntryState,
}

impl DockableWindow for SurfacingPropertiesPanel {}

impl SurfacingPropertiesPanel {
    pub(crate) fn register_dockable(&self, registry: &mut DockRegistry) -> Result<(), String> {
        registry.register::<Self>(DOCK_TITLE, &self.open)
    }

    pub(crate) fn synchronize(&mut self, state: &GuiCommandState) {
        let should_open = is_panel_active(state);
        if self.open.is_open() != should_open {
            self.open.set_open(should_open);
        }
        if self.last_tool != state.advanced_surfacing.active_surfacing_tool {
            self.last_tool = state.advanced_surfacing.active_surfacing_tool;
            self.active_slot = 0;
            self.expr_drafts.clear();
            self.curve_coord_entry.reset();
        }
    }

    pub(crate) fn close(&mut self, actions: &mut Vec<GuiShellAction>) {
        if self.open.is_open() {
            self.open.set_open(false);
            self.expr_drafts.clear();
            self.curve_coord_entry.reset();
            actions.push(GuiShellAction::AdvancedSurfacing(
                GuiAdvancedSurfacingAction::CancelSurfacingTool,
            ));
        }
    }

    pub(crate) fn panel(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        area: crate::application::document_creation::workspaces::WorkspaceArea,
        actions: &mut Vec<GuiShellAction>,
    ) {
        self.synchronize(state);
        let Some(kind) = state.advanced_surfacing.active_surfacing_tool else {
            return;
        };
        if !is_panel_active(state) {
            return;
        }
        let params = &state.advanced_surfacing.active_tool_params;
        let expressions = &state.advanced_surfacing.active_tool_param_expressions;
        let pick_mode = state.advanced_surfacing.active_tool_pick_mode;
        let visible_fields = tool_option_fields_for_params(kind, pick_mode, params);
        let show_inputs = should_show_inputs_section(state);
        let editing_suffix = if state
            .advanced_surfacing
            .active_tool_editing_feature
            .is_some()
        {
            " (Edit)"
        } else {
            ""
        };
        let title = format!("{}{editing_suffix}{WINDOW_ID_SUFFIX}", window_title(kind));
        let height = estimated_height(ui, state, visible_fields.len(), show_inputs);
        crate::widget_abi::fit_viewport_properties(ui, &title, area, [DIALOG_WIDTH, height]);
        let _border = crate::theme::property_window_border(ui);
        let mut open = true;
        Self::dockable_window(ui, &title, &mut open).build(|| {
            crate::theme::floating_property_shadow(ui);
            ui.text_wrapped(command_prompt(kind));
            if show_inputs {
                ui.separator();
                sections::draw_inputs_section(ui, state, &mut self.active_slot, actions);
                curve_coord_input::draw_curve_coordinate_entry(
                    ui,
                    state,
                    &mut self.curve_coord_entry,
                    actions,
                );
            }
            ui.separator();
            sections::draw_grouped_params(
                ui,
                &visible_fields,
                params,
                expressions,
                &mut self.expr_drafts,
                actions,
            );
            ui.separator();
            sections::draw_diagnostics_section(ui, state, actions);
            ui.separator();
            sections::draw_footer_buttons(ui, state, kind, &mut self.expr_drafts, actions);
        });
        let escape_cancel =
            !ui.is_any_item_active() && ui.is_key_pressed_no_repeat(imgui::Key::Escape);
        if !open || escape_cancel {
            self.open.set_open(false);
            actions.push(GuiShellAction::AdvancedSurfacing(
                GuiAdvancedSurfacingAction::CancelSurfacingTool,
            ));
        }
    }
}

fn is_panel_active(state: &GuiCommandState) -> bool {
    state.advanced_surfacing.active_surfacing_tool.is_some()
        && state.document.is_some()
        && state.authoring != GuiAuthoringContext::Sketch
}

pub(crate) fn should_show_inputs_section(state: &GuiCommandState) -> bool {
    state.advanced_surfacing.active_tool_required_picks > 0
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
    let base = 150.0 + ((param_count.max(1) + input_rows) as f32) * row;
    base.clamp(220.0, 620.0)
}

#[cfg(test)]
#[path = "surfacing_tool_dialog_tests.rs"]
mod tests;

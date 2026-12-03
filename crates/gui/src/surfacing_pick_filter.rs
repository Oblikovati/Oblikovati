// SPDX-License-Identifier: GPL-2.0-only
//! Advanced Surfacing GUI pick-filter presets, workspace state, and shell actions (M49, #4248).

use crate::GuiCommandState;

/// Surface & NURBS pick-filter preset exposed on the Advanced Surfaces > Select panel (#4248).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum GuiSurfacePickFilter {
    #[default]
    All,
    Curve,
    Surface,
    Cv,
    Hull,
    TrimEdge,
    Construction,
}

impl GuiSurfacePickFilter {
    /// Ordered P0 surface/NURBS pick-filter presets for ribbon controls.
    pub const ALL: [Self; 7] = [
        Self::All,
        Self::Curve,
        Self::Surface,
        Self::Cv,
        Self::Hull,
        Self::TrimEdge,
        Self::Construction,
    ];

    /// Visible ribbon label matching `RIBBON-DESIGN.md` / `ribbon-map.json`.
    /// Example: `GuiSurfacePickFilter::Cv.label() == "CV"`.
    pub fn label(self) -> &'static str {
        match self {
            Self::All => "Select",
            Self::Curve => "Curve",
            Self::Surface => "Surface",
            Self::Cv => "CV",
            Self::Hull => "Hull",
            Self::TrimEdge => "Trim Edge",
            Self::Construction => "Construction",
        }
    }

    /// Canonical command ID matching `crates/automation/src/ribbon/ribbon_advanced_surfacing.rs`.
    pub fn command_id(self) -> &'static str {
        match self {
            Self::All => "Surfacing.PickObject",
            Self::Curve => "Surfacing.PickCurve",
            Self::Surface => "Surfacing.PickSurface",
            Self::Cv => "Surfacing.PickCv",
            Self::Hull => "Surfacing.PickHull",
            Self::TrimEdge => "Surfacing.PickTrimEdge",
            Self::Construction => "Surfacing.PickConstruction",
        }
    }
}

/// Snapshot of Advanced Surfacing workspace & P0 foundation state on `GuiCommandState`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GuiAdvancedSurfacingState {
    /// Exposes the `Advanced Surfaces` ribbon tab on Part documents when enabled.
    pub workspace_enabled: bool,
    /// Active surface/NURBS pick filter mode.
    pub pick_filter: GuiSurfacePickFilter,
    /// Name of the active construction plane (`cplane#1`), if any.
    pub active_construction_plane: Option<String>,
}

/// Shell actions dispatched by the Advanced Surfaces ribbon tab and pick-filter controls.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuiAdvancedSurfacingAction {
    SetWorkspaceEnabled(bool),
    SetPickFilter(GuiSurfacePickFilter),
    ClearSelection,
    CreateConstructionPlane,
    ToggleConstructionPlane,
    CenterPivot,
}

impl GuiAdvancedSurfacingAction {
    /// Determine whether an Advanced Surfacing P0 action is enabled for the active document.
    pub fn enabled(self, state: &GuiCommandState) -> bool {
        use oblikovati_api::types::DOCUMENT_PART;
        if matches!(self, Self::SetWorkspaceEnabled(_)) {
            return state.document.is_some() && state.document_type == Some(DOCUMENT_PART);
        }
        state.document.is_some()
            && !state.transaction_open
            && state.authoring != crate::GuiAuthoringContext::Sketch
            && state.document_type == Some(DOCUMENT_PART)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use oblikovati_api::types::{DOCUMENT_ASSEMBLY, DOCUMENT_PART};

    #[test]
    fn surface_pick_filter_presets_have_unique_labels_and_command_ids() {
        let mut labels = std::collections::BTreeSet::new();
        let mut ids = std::collections::BTreeSet::new();
        for preset in GuiSurfacePickFilter::ALL {
            assert!(labels.insert(preset.label()));
            assert!(ids.insert(preset.command_id()));
        }
        assert_eq!(labels.len(), 7);
    }

    #[test]
    fn surfacing_actions_are_enabled_only_on_idle_part_documents() {
        let mut state = GuiCommandState::default();
        let action = GuiAdvancedSurfacingAction::SetPickFilter(GuiSurfacePickFilter::Cv);
        assert!(!action.enabled(&state));

        state.document = Some(1);
        state.document_type = Some(DOCUMENT_ASSEMBLY);
        assert!(!action.enabled(&state));

        state.document_type = Some(DOCUMENT_PART);
        assert!(action.enabled(&state));

        state.authoring = crate::GuiAuthoringContext::Sketch;
        assert!(!action.enabled(&state));
    }
}

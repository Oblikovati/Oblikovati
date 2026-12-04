// SPDX-License-Identifier: GPL-2.0-only
//! Aggregated Studio workspace state owned by `DesktopOwner` for Studio Menu workflows
//! (Animation, Display, Preferences, Utilities, Visualization, and Workspace Windows;
//! Milestone M49; Refs #4260, #4261).

use super::{
    StudioAnimationState, StudioDisplayState, StudioPreferencesState, StudioUtilitiesState,
    StudioVisualizationState, StudioWindowsState,
};

/// Live Studio workspace state owned by the desktop shell (`DesktopOwner`).
#[derive(Clone, Debug, Default)]
pub struct StudioWorkspaceState {
    pub animation: StudioAnimationState,
    pub display: StudioDisplayState,
    pub preferences: StudioPreferencesState,
    pub utilities: StudioUtilitiesState,
    pub visualization: StudioVisualizationState,
    pub windows: StudioWindowsState,
}

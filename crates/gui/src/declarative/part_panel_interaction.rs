// SPDX-License-Identifier: GPL-2.0-only
//! Stateful viewport interaction tracker for declarative Part feature panels (#4305).

use super::part_panels::PartPanelKind;

/// Stateful viewport interaction tracker for the active declarative Part feature panel.
///
/// The active tool owns the selected items, thus an edit starts with the items of the feature.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PartPanelInteraction {
    active_panel: Option<PartPanelKind>,
}

impl PartPanelInteraction {
    /// Activate `kind` as the current live Part feature panel .
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::{PartPanelInteraction, PartPanelKind};
    /// let mut state = PartPanelInteraction::default();
    /// state.activate(PartPanelKind::Fillet);
    /// assert_eq!(state.active_panel(), Some(PartPanelKind::Fillet));
    /// ```
    pub fn activate(&mut self, kind: PartPanelKind) {
        self.active_panel = Some(kind);
    }

    /// Return `true` when a declarative Part feature panel is currently armed.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::{PartPanelInteraction, PartPanelKind};
    /// let mut state = PartPanelInteraction::default();
    /// assert!(!state.is_active());
    /// state.activate(PartPanelKind::Coil);
    /// assert!(state.is_active());
    /// ```
    pub const fn is_active(&self) -> bool {
        self.active_panel.is_some()
    }

    /// Clear the active Part feature panel and picks, returning the dismissed kind.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::{PartPanelInteraction, PartPanelKind};
    /// let mut state = PartPanelInteraction::default();
    /// state.activate(PartPanelKind::Shell);
    /// assert_eq!(state.cancel(), Some(PartPanelKind::Shell));
    /// assert_eq!(state.cancel(), None);
    /// ```
    pub fn cancel(&mut self) -> Option<PartPanelKind> {
        self.active_panel.take()
    }

    /// Return the currently armed Part feature panel kind, if any.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::{PartPanelInteraction, PartPanelKind};
    /// let mut state = PartPanelInteraction::default();
    /// assert_eq!(state.active_panel(), None);
    /// state.activate(PartPanelKind::Hole);
    /// assert_eq!(state.active_panel(), Some(PartPanelKind::Hole));
    /// ```
    pub const fn active_panel(&self) -> Option<PartPanelKind> {
        self.active_panel
    }

    /// Return the viewport prompt for the active Part feature panel, if any.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::{PartPanelInteraction, PartPanelKind};
    /// let mut state = PartPanelInteraction::default();
    /// assert_eq!(state.active_prompt(), None);
    /// state.activate(PartPanelKind::Extrude);
    /// assert_eq!(state.active_prompt(), Some(PartPanelKind::Extrude.viewport_prompt()));
    /// ```
    pub fn active_prompt(&self) -> Option<&'static str> {
        self.active_panel.map(PartPanelKind::viewport_prompt)
    }
}

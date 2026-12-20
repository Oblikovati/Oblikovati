// SPDX-License-Identifier: GPL-2.0-only
//! Stateful viewport interaction tracker for declarative Part feature panels (#4305).

use super::part_panels::PartPanelKind;

/// Stateful viewport interaction tracker for the active declarative Part feature panel.
///
/// Tracks the armed [`PartPanelKind`] and viewport-picked entity references only; committed edits
/// update the viewport via `DesktopRuntime::sync_display_from_workspace`, while uncommitted
/// preview geometry is owned by the tool/kernel evaluation path.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PartPanelInteraction {
    active_panel: Option<PartPanelKind>,
    picked_refs: Vec<String>,
}

impl PartPanelInteraction {
    /// Activate `kind` as the current live Part feature panel and reset pick state.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::{PartPanelInteraction, PartPanelKind};
    /// let mut state = PartPanelInteraction::default();
    /// state.activate(PartPanelKind::Fillet);
    /// assert_eq!(state.active_panel(), Some(PartPanelKind::Fillet));
    /// assert!(state.picked_refs().is_empty());
    /// ```
    pub fn activate(&mut self, kind: PartPanelKind) {
        self.active_panel = Some(kind);
        self.picked_refs.clear();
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
        self.picked_refs.clear();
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

    /// Record a viewport entity pick for the active panel.
    /// Returns `false` when no panel is active or the reference is already picked.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::{PartPanelInteraction, PartPanelKind};
    /// let mut state = PartPanelInteraction::default();
    /// assert!(!state.record_pick("body/0/edge/1"));
    /// state.activate(PartPanelKind::Chamfer);
    /// assert!(state.record_pick("body/0/edge/1"));
    /// assert!(!state.record_pick("body/0/edge/1"));
    /// ```
    pub fn record_pick(&mut self, entity_ref: impl Into<String>) -> bool {
        if self.active_panel.is_none() {
            return false;
        }
        let key = entity_ref.into();
        if self.picked_refs.contains(&key) {
            return false;
        }
        self.picked_refs.push(key);
        true
    }

    /// Return the entity references picked in the viewport for the active panel.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::{PartPanelInteraction, PartPanelKind};
    /// let mut state = PartPanelInteraction::default();
    /// state.activate(PartPanelKind::Fillet);
    /// state.record_pick("body/0/edge/3");
    /// assert_eq!(state.picked_refs(), ["body/0/edge/3"]);
    /// ```
    pub fn picked_refs(&self) -> &[String] {
        &self.picked_refs
    }
}

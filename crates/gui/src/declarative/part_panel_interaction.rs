// SPDX-License-Identifier: GPL-2.0-only
//! Stateful viewport interaction tracker for declarative Part feature panels (#4305).

use super::part_panels::PartPanelKind;

/// Stateful viewport interaction tracker for the active declarative Part feature panel.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PartPanelInteraction {
    active_panel: Option<PartPanelKind>,
    picked_refs: Vec<String>,
    preview_dirty: bool,
}

impl PartPanelInteraction {
    /// Activate `kind` as the current live Part feature panel and reset pick/preview state.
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
        self.preview_dirty = false;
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

    /// Commit the active Part feature panel with its accumulated picks, optionally keeping it open.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::{PartPanelInteraction, PartPanelKind};
    /// let mut state = PartPanelInteraction::default();
    /// state.activate(PartPanelKind::Thread);
    /// state.record_pick("body/0/face/0");
    /// let (kind, picks) = state.commit(false).unwrap();
    /// assert_eq!(kind, PartPanelKind::Thread);
    /// assert_eq!(picks, vec!["body/0/face/0"]);
    /// assert!(!state.is_active());
    /// ```
    pub fn commit(&mut self, keep_open: bool) -> Option<(PartPanelKind, Vec<String>)> {
        let kind = self.active_panel?;
        let picks = std::mem::take(&mut self.picked_refs);
        self.preview_dirty = false;
        if !keep_open {
            self.active_panel = None;
        }
        Some((kind, picks))
    }

    /// Clear the active Part feature panel, picks, and preview state, returning the dismissed kind.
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
        self.preview_dirty = false;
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

    /// Record a viewport entity pick for the active panel and flag preview regeneration.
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
        self.preview_dirty = true;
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

    /// Return `true` when viewport picks changed and preview geometry should be rebuilt.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::{PartPanelInteraction, PartPanelKind};
    /// let mut state = PartPanelInteraction::default();
    /// state.activate(PartPanelKind::Draft);
    /// assert!(!state.preview_dirty());
    /// state.record_pick("body/0/face/2");
    /// assert!(state.preview_dirty());
    /// ```
    pub const fn preview_dirty(&self) -> bool {
        self.preview_dirty
    }

    /// Acknowledge that the live viewport preview has been regenerated.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::{PartPanelInteraction, PartPanelKind};
    /// let mut state = PartPanelInteraction::default();
    /// state.activate(PartPanelKind::Draft);
    /// state.record_pick("body/0/face/2");
    /// state.clear_preview_dirty();
    /// assert!(!state.preview_dirty());
    /// ```
    pub fn clear_preview_dirty(&mut self) {
        self.preview_dirty = false;
    }
}

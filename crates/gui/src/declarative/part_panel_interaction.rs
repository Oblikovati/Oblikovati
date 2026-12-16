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
    pub fn cancel(&mut self) -> Option<PartPanelKind> {
        self.picked_refs.clear();
        self.preview_dirty = false;
        self.active_panel.take()
    }

    /// Return the currently armed Part feature panel kind, if any.
    pub const fn active_panel(&self) -> Option<PartPanelKind> {
        self.active_panel
    }

    /// Return the viewport prompt for the active Part feature panel, if any.
    pub fn active_prompt(&self) -> Option<&'static str> {
        self.active_panel.map(PartPanelKind::viewport_prompt)
    }

    /// Record a viewport entity pick for the active panel and flag preview regeneration.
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

    /// Clear recorded viewport picks and flag preview regeneration.
    pub fn clear_picks(&mut self) {
        self.picked_refs.clear();
        self.preview_dirty = true;
    }

    /// Return the entity references picked in the viewport for the active panel.
    pub fn picked_refs(&self) -> &[String] {
        &self.picked_refs
    }

    /// Return `true` when viewport picks changed and preview geometry should be rebuilt.
    pub const fn preview_dirty(&self) -> bool {
        self.preview_dirty
    }

    /// Acknowledge that the live viewport preview has been regenerated.
    pub fn clear_preview_dirty(&mut self) {
        self.preview_dirty = false;
    }
}

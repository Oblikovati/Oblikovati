// SPDX-License-Identifier: GPL-2.0-only
//! Interactive 2D sketch HUD, constraint glyph, and viewport state (#4306).

use super::SketchPanelKind;

/// Live heads-up display (HUD) placement field displayed near the 2D sketch cursor.
#[derive(Clone, Debug, PartialEq)]
pub struct SketchHudField {
    pub id: String,
    pub label: String,
    pub value: String,
    pub locked: bool,
}

/// Typed viewport action emitted by [`SketchPanelInteraction`].
#[derive(Clone, Debug, PartialEq)]
pub enum SketchViewportAction {
    PlacePoint {
        kind: SketchPanelKind,
        point_cm: [f64; 2],
    },
    CommitHudField {
        kind: SketchPanelKind,
        field_id: String,
        value: String,
    },
    ToggleConstraintGlyphs(bool),
    ToggleDofGlyphs(bool),
    Cancel,
}

/// Stateful 2D sketch viewport interaction hook managing active tool, HUD fields,
/// picks, and constraint/DOF glyph visibility.
#[derive(Clone, Debug)]
pub struct SketchPanelInteraction {
    active_panel: Option<SketchPanelKind>,
    picks_cm: Vec<[f64; 2]>,
    hud_fields: Vec<SketchHudField>,
    constraint_glyphs_visible: bool,
    dof_glyphs_visible: bool,
}

impl Default for SketchPanelInteraction {
    fn default() -> Self {
        Self {
            active_panel: None,
            picks_cm: Vec::new(),
            hud_fields: Vec::new(),
            constraint_glyphs_visible: true,
            dof_glyphs_visible: false,
        }
    }
}

impl SketchPanelInteraction {
    /// Activate a declarative 2D Sketch panel and seed its default HUD placement fields.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::{SketchPanelInteraction, SketchPanelKind};
    /// let mut hook = SketchPanelInteraction::default();
    /// hook.activate(SketchPanelKind::Line);
    /// assert_eq!(hook.active_panel(), Some(SketchPanelKind::Line));
    /// ```
    pub fn activate(&mut self, kind: SketchPanelKind) {
        self.active_panel = Some(kind);
        self.picks_cm.clear();
        self.hud_fields = default_hud_fields(kind);
    }

    /// Cancel the active sketch panel interaction and clear transient picks and HUD fields.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::{SketchPanelInteraction, SketchViewportAction};
    /// let mut hook = SketchPanelInteraction::default();
    /// assert_eq!(hook.cancel(), SketchViewportAction::Cancel);
    /// ```
    pub fn cancel(&mut self) -> SketchViewportAction {
        self.active_panel = None;
        self.picks_cm.clear();
        self.hud_fields.clear();
        SketchViewportAction::Cancel
    }

    /// Return the currently active 2D sketch panel kind, if any.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::SketchPanelInteraction;
    /// let hook = SketchPanelInteraction::default();
    /// assert_eq!(hook.active_panel(), None);
    /// ```
    pub fn active_panel(&self) -> Option<SketchPanelKind> {
        self.active_panel
    }

    /// Return the status-bar and AccessKit prompt for the active sketch panel, if open.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::{SketchPanelInteraction, SketchPanelKind};
    /// let mut hook = SketchPanelInteraction::default();
    /// hook.activate(SketchPanelKind::Offset);
    /// assert!(hook.active_prompt().is_some());
    /// ```
    pub fn active_prompt(&self) -> Option<&'static str> {
        self.active_panel.map(SketchPanelKind::viewport_prompt)
    }

    /// Record a 2D sketch viewport click in sketch-plane centimeters.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::{SketchPanelInteraction, SketchPanelKind, SketchViewportAction};
    /// let mut hook = SketchPanelInteraction::default();
    /// hook.activate(SketchPanelKind::Line);
    /// assert_eq!(
    ///     hook.record_pick([1.0, 2.0]),
    ///     Some(SketchViewportAction::PlacePoint {
    ///         kind: SketchPanelKind::Line,
    ///         point_cm: [1.0, 2.0],
    ///     })
    /// );
    /// ```
    pub fn record_pick(&mut self, point_cm: [f64; 2]) -> Option<SketchViewportAction> {
        let kind = self.active_panel?;
        self.picks_cm.push(point_cm);
        Some(SketchViewportAction::PlacePoint { kind, point_cm })
    }

    /// Return all recorded 2D sketch picks for the active tool.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::SketchPanelInteraction;
    /// let hook = SketchPanelInteraction::default();
    /// assert!(hook.picks_cm().is_empty());
    /// ```
    pub fn picks_cm(&self) -> &[[f64; 2]] {
        &self.picks_cm
    }

    /// Return the active HUD placement fields for the current sketch tool.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::{SketchPanelInteraction, SketchPanelKind};
    /// let mut hook = SketchPanelInteraction::default();
    /// hook.activate(SketchPanelKind::Circle);
    /// assert!(!hook.hud_fields().is_empty());
    /// ```
    pub fn hud_fields(&self) -> &[SketchHudField] {
        &self.hud_fields
    }

    /// Update and lock a HUD placement field by `field_id`, returning a commit action.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::{SketchPanelInteraction, SketchPanelKind};
    /// let mut hook = SketchPanelInteraction::default();
    /// hook.activate(SketchPanelKind::Line);
    /// assert!(hook.commit_hud_field("length", "25 mm").is_some());
    /// ```
    pub fn commit_hud_field(
        &mut self,
        field_id: &str,
        value: impl Into<String>,
    ) -> Option<SketchViewportAction> {
        let kind = self.active_panel?;
        let val = value.into();
        let field = self.hud_fields.iter_mut().find(|f| f.id == field_id)?;
        field.value = val.clone();
        field.locked = true;
        Some(SketchViewportAction::CommitHudField {
            kind,
            field_id: field_id.to_owned(),
            value: val,
        })
    }

    /// Toggle 2D sketch constraint glyph visibility and return the emitted viewport action.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::SketchPanelInteraction;
    /// let mut hook = SketchPanelInteraction::default();
    /// hook.set_constraint_glyphs_visible(false);
    /// assert!(!hook.constraint_glyphs_visible());
    /// ```
    pub fn set_constraint_glyphs_visible(&mut self, visible: bool) -> SketchViewportAction {
        self.constraint_glyphs_visible = visible;
        SketchViewportAction::ToggleConstraintGlyphs(visible)
    }

    /// Return whether 2D sketch constraint glyphs are currently visible.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::SketchPanelInteraction;
    /// assert!(SketchPanelInteraction::default().constraint_glyphs_visible());
    /// ```
    pub fn constraint_glyphs_visible(&self) -> bool {
        self.constraint_glyphs_visible
    }

    /// Toggle 2D sketch degree-of-freedom glyph visibility and return the emitted action.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::SketchPanelInteraction;
    /// let mut hook = SketchPanelInteraction::default();
    /// hook.set_dof_glyphs_visible(true);
    /// assert!(hook.dof_glyphs_visible());
    /// ```
    pub fn set_dof_glyphs_visible(&mut self, visible: bool) -> SketchViewportAction {
        self.dof_glyphs_visible = visible;
        SketchViewportAction::ToggleDofGlyphs(visible)
    }

    /// Return whether 2D sketch degree-of-freedom glyphs are currently visible.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::SketchPanelInteraction;
    /// assert!(!SketchPanelInteraction::default().dof_glyphs_visible());
    /// ```
    pub fn dof_glyphs_visible(&self) -> bool {
        self.dof_glyphs_visible
    }
}

fn default_hud_fields(kind: SketchPanelKind) -> Vec<SketchHudField> {
    match kind {
        SketchPanelKind::Line => vec![hud("length", "Length"), hud("angle", "Angle")],
        SketchPanelKind::Rectangle => vec![hud("width", "Width"), hud("height", "Height")],
        SketchPanelKind::Circle => vec![hud("diameter", "Diameter")],
        SketchPanelKind::Arc => vec![hud("radius", "Radius"), hud("sweep", "Sweep Angle")],
        SketchPanelKind::Fillet | SketchPanelKind::Chamfer | SketchPanelKind::Offset => {
            vec![hud("distance", "Distance")]
        }
        SketchPanelKind::DimensionProperties => vec![hud("expression", "Expression")],
        _ => vec![hud("x", "X"), hud("y", "Y")],
    }
}

fn hud(id: &str, label: &str) -> SketchHudField {
    SketchHudField {
        id: id.into(),
        label: label.into(),
        value: String::new(),
        locked: false,
    }
}

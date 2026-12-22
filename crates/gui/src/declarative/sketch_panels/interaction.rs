// SPDX-License-Identifier: GPL-2.0-only
//! Interactive 2D sketch HUD, constraint glyph, and viewport state (#4306).

use super::SketchPanelKind;
use super::hud_focus::HudFocus;
use crate::PropertyPanelEvent;
use oblikovati_command_core::PanelValue;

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
    Commit {
        kind: SketchPanelKind,
        keep_open: bool,
    },
    ToggleConstraintGlyphs(bool),
    ToggleDofGlyphs(bool),
    Cancel,
}

/// Format a [`PanelValue`] into clean user-facing domain text (never Debug `{value:?}`).
///
/// # Example
/// ```
/// use oblikovati_command_core::PanelValue;
/// use oblikovati_gui::sketch_panels::format_panel_value;
/// assert_eq!(format_panel_value(&PanelValue::Expression("25 mm".into())), "25 mm");
/// ```
pub fn format_panel_value(value: &PanelValue) -> String {
    match value {
        PanelValue::Expression(s) | PanelValue::Choice(s) | PanelValue::Text(s) => s.clone(),
        PanelValue::Toggle(flag) => flag.to_string(),
        PanelValue::Quantity(qty) => qty.value.to_string(),
        PanelValue::Selection(items) => items.join(","),
    }
}

/// Stateful 2D sketch viewport interaction hook managing active tool, HUD fields,
/// picks, and constraint/DOF glyph visibility.
#[derive(Clone, Debug)]
pub struct SketchPanelInteraction {
    active_panel: Option<SketchPanelKind>,
    picks_cm: Vec<[f64; 2]>,
    pub(super) hud_fields: Vec<SketchHudField>,
    pub(super) hud_focus: HudFocus,
    constraint_glyphs_visible: bool,
    dof_glyphs_visible: bool,
}

impl Default for SketchPanelInteraction {
    fn default() -> Self {
        Self {
            active_panel: None,
            picks_cm: Vec::new(),
            hud_fields: Vec::new(),
            hud_focus: HudFocus::default(),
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
        self.hud_focus.clear();
    }

    /// Commit the active sketch panel, clearing transient state when `!keep_open`.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::{SketchPanelInteraction, SketchPanelKind, SketchViewportAction};
    /// let mut hook = SketchPanelInteraction::default();
    /// hook.activate(SketchPanelKind::Circle);
    /// assert_eq!(
    ///     hook.commit(false),
    ///     Some(SketchViewportAction::Commit { kind: SketchPanelKind::Circle, keep_open: false })
    /// );
    /// ```
    pub fn commit(&mut self, keep_open: bool) -> Option<SketchViewportAction> {
        let kind = self.active_panel?;
        self.picks_cm.clear();
        self.hud_focus.clear();
        if !keep_open {
            self.active_panel = None;
            self.hud_fields.clear();
        }
        Some(SketchViewportAction::Commit { kind, keep_open })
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
        self.hud_focus.clear();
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

    /// Record a 2D sketch viewport click in sketch-plane centimeters. The first pick on a
    /// panel with HUD fields focuses its first dimension field (ADR-0048 level 2).
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::{SketchPanelInteraction, SketchPanelKind, SketchViewportAction};
    /// let mut hook = SketchPanelInteraction::default();
    /// hook.activate(SketchPanelKind::Line);
    /// assert!(hook.record_pick([1.0, 2.0]).is_some());
    /// ```
    pub fn record_pick(&mut self, point_cm: [f64; 2]) -> Option<SketchViewportAction> {
        let kind = self.active_panel?;
        self.picks_cm.push(point_cm);
        self.hud_focus.arm(self.hud_fields.len());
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

    /// Update (or record) and lock a HUD placement or panel field by `field_id`.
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
        upsert_hud_field(&mut self.hud_fields, field_id, &val);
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

    /// Synchronize declarative property-panel events into 2D sketch HUD and glyph state.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::SketchPanelInteraction;
    /// let mut hook = SketchPanelInteraction::default();
    /// hook.sync_panel_events(&[]);
    /// assert_eq!(hook.active_panel(), None);
    /// ```
    pub fn sync_panel_events(&mut self, panel_events: &[PropertyPanelEvent]) {
        for ev in panel_events {
            self.sync_single_panel_event(ev);
        }
    }

    fn sync_single_panel_event(&mut self, event: &PropertyPanelEvent) {
        match event {
            PropertyPanelEvent::Ok => {
                let _ = self.commit(false);
            }
            PropertyPanelEvent::Apply => {
                let _ = self.commit(true);
            }
            PropertyPanelEvent::Cancel => {
                let _ = self.cancel();
            }
            PropertyPanelEvent::FieldChanged { field_id, value } => {
                self.sync_field_value(field_id, value);
            }
            _ => {}
        }
    }

    fn sync_field_value(&mut self, field_id: &str, value: &PanelValue) {
        if let PanelValue::Toggle(flag) = value {
            if field_id == "show_constraints" {
                let _ = self.set_constraint_glyphs_visible(*flag);
            } else if field_id == "show_dof" {
                let _ = self.set_dof_glyphs_visible(*flag);
            }
        }
        let _ = self.commit_hud_field(field_id, format_panel_value(value));
    }
}

fn upsert_hud_field(fields: &mut Vec<SketchHudField>, field_id: &str, val: &str) {
    if let Some(field) = fields.iter_mut().find(|f| f.id == field_id) {
        field.value = val.to_owned();
        field.locked = true;
        return;
    }
    fields.push(SketchHudField {
        id: field_id.to_owned(),
        label: field_id.to_owned(),
        value: val.to_owned(),
        locked: true,
    });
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
        kind if is_pick_only(kind) => Vec::new(),
        _ => vec![hud("x", "X"), hud("y", "Y")],
    }
}

fn is_pick_only(kind: SketchPanelKind) -> bool {
    matches!(
        kind,
        SketchPanelKind::Trim
            | SketchPanelKind::Extend
            | SketchPanelKind::Split
            | SketchPanelKind::Mirror
            | SketchPanelKind::ProjectGeometry
            | SketchPanelKind::ConstraintGlyphs
            | SketchPanelKind::DofGlyphs
    )
}

fn hud(id: &str, label: &str) -> SketchHudField {
    SketchHudField {
        id: id.into(),
        label: label.into(),
        value: String::new(),
        locked: false,
    }
}

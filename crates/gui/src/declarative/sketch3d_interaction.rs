// SPDX-License-Identifier: GPL-2.0-only
//! Viewport pick, triad drag, and OK/Apply commit state for declarative 3D Sketch panels (#4303).

use super::Sketch3DPanelKind;
use std::collections::BTreeMap;

/// Active 3D Triad axis or plane handle being dragged during a 3D Sketch operation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Sketch3DTriadAxis {
    X,
    Y,
    Z,
    Xy,
    Yz,
    Xz,
}

impl Sketch3DTriadAxis {
    /// Project a raw 3D displacement vector onto this triad axis or plane constraint.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::Sketch3DTriadAxis;
    /// assert_eq!(Sketch3DTriadAxis::X.constrain_delta([3.0, 4.0, 5.0]), [3.0, 0.0, 0.0]);
    /// ```
    pub const fn constrain_delta(self, delta: [f64; 3]) -> [f64; 3] {
        match self {
            Self::X => [delta[0], 0.0, 0.0],
            Self::Y => [0.0, delta[1], 0.0],
            Self::Z => [0.0, 0.0, delta[2]],
            Self::Xy => [delta[0], delta[1], 0.0],
            Self::Yz => [0.0, delta[1], delta[2]],
            Self::Xz => [delta[0], 0.0, delta[2]],
        }
    }
}

/// Active 3D Triad drag gesture state for 3D Sketch tools (Line, Spline, Transform, Move).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sketch3DTriadDrag {
    pub axis: Sketch3DTriadAxis,
    pub origin: [f64; 3],
    pub current: [f64; 3],
    pub active: bool,
}

impl Sketch3DTriadDrag {
    /// Return the constrained 3D displacement vector from drag origin to current cursor point.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::{Sketch3DTriadAxis, Sketch3DTriadDrag};
    /// let drag = Sketch3DTriadDrag { axis: Sketch3DTriadAxis::Z, origin: [0.0; 3], current: [1.0, 2.0, 3.0], active: true };
    /// assert_eq!(drag.delta(), [0.0, 0.0, 3.0]);
    /// ```
    pub fn delta(&self) -> [f64; 3] {
        let raw = [
            self.current[0] - self.origin[0],
            self.current[1] - self.origin[1],
            self.current[2] - self.origin[2],
        ];
        self.axis.constrain_delta(raw)
    }
}

/// Action emitted by [`Sketch3DPanelInteraction`] when the viewport or property panel interacts.
#[derive(Clone, Debug, PartialEq)]
pub enum Sketch3DViewportAction {
    Pick {
        kind: Sketch3DPanelKind,
        entity: String,
        point: [f64; 3],
        pick_count: usize,
    },
    TriadDrag {
        kind: Sketch3DPanelKind,
        axis: Sketch3DTriadAxis,
        delta: [f64; 3],
    },
    Commit {
        kind: Sketch3DPanelKind,
        picks: Vec<([f64; 3], String)>,
        triad_delta: [f64; 3],
    },
    Cancel,
}

/// Active 3D Sketch declarative panel state owned by `DesktopRuntime`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sketch3DPanelInteraction {
    active_panel: Option<Sketch3DPanelKind>,
    picks: Vec<([f64; 3], String)>,
    selector_picks: BTreeMap<String, Vec<([f64; 3], String)>>,
    fields: BTreeMap<String, String>,
    triad: Option<Sketch3DTriadDrag>,
}

impl Sketch3DPanelInteraction {
    /// Activate a declarative 3D Sketch panel (`state.activate(Sketch3DPanelKind::Line)`).
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::{Sketch3DPanelInteraction, Sketch3DPanelKind};
    /// let mut state = Sketch3DPanelInteraction::default();
    /// state.activate(Sketch3DPanelKind::Line);
    /// assert_eq!(state.active_panel(), Some(Sketch3DPanelKind::Line));
    /// ```
    pub fn activate(&mut self, kind: Sketch3DPanelKind) {
        self.active_panel = Some(kind);
        self.picks.clear();
        self.selector_picks.clear();
        self.fields.clear();
        self.triad = None;
    }

    /// Clear any active 3D Sketch panel and return whether one was active (`state.cancel()`).
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::{Sketch3DPanelInteraction, Sketch3DPanelKind};
    /// let mut state = Sketch3DPanelInteraction::default();
    /// state.activate(Sketch3DPanelKind::Line);
    /// assert!(state.cancel());
    /// assert!(!state.cancel());
    /// ```
    pub fn cancel(&mut self) -> bool {
        self.picks.clear();
        self.selector_picks.clear();
        self.fields.clear();
        self.triad = None;
        self.active_panel.take().is_some()
    }

    /// Record a property-panel field edit (`state.set_field("radius", "10 mm".into())`).
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::{Sketch3DPanelInteraction, Sketch3DPanelKind};
    /// let mut state = Sketch3DPanelInteraction::default();
    /// state.activate(Sketch3DPanelKind::Line);
    /// state.set_field("radius", "10 mm".into());
    /// assert_eq!(state.field("radius"), Some("10 mm"));
    /// ```
    pub fn set_field(&mut self, field_id: &str, value: String) {
        self.fields.insert(field_id.to_owned(), value);
    }

    /// Read a recorded property-panel field value, if any (`state.field("radius")`).
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::{Sketch3DPanelInteraction};
    /// let state = Sketch3DPanelInteraction::default();
    /// assert_eq!(state.field("radius"), None);
    /// ```
    pub fn field(&self, field_id: &str) -> Option<&str> {
        self.fields.get(field_id).map(String::as_str)
    }

    /// Route a 3D viewport entity/point pick into the active 3D Sketch tool.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::{Sketch3DPanelInteraction, Sketch3DPanelKind};
    /// let mut state = Sketch3DPanelInteraction::default();
    /// state.activate(Sketch3DPanelKind::Line);
    /// assert!(state.handle_viewport_pick("line:1", [1.0, 0.0, 0.0]).is_some());
    /// assert_eq!(state.picks().len(), 1);
    /// ```
    pub fn handle_viewport_pick(
        &mut self,
        entity: &str,
        point: [f64; 3],
    ) -> Option<Sketch3DViewportAction> {
        let kind = self.active_panel?;
        self.picks.push((point, entity.to_owned()));
        Some(Sketch3DViewportAction::Pick {
            kind,
            entity: entity.to_owned(),
            point,
            pick_count: self.picks.len(),
        })
    }

    /// Route a 3D viewport pick into a specific property-panel selector, respecting `max_count`.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::{Sketch3DPanelInteraction, Sketch3DPanelKind};
    /// let mut state = Sketch3DPanelInteraction::default();
    /// state.activate(Sketch3DPanelKind::SmoothG2);
    /// assert!(state.handle_selector_pick("spline", "spline:1", [0.0; 3], Some(1)).is_some());
    /// assert_eq!(state.selector_picks("spline").len(), 1);
    /// ```
    pub fn handle_selector_pick(
        &mut self,
        selector_id: &str,
        entity: &str,
        point: [f64; 3],
        max_count: Option<usize>,
    ) -> Option<Sketch3DViewportAction> {
        let kind = self.active_panel?;
        let slot = self
            .selector_picks
            .entry(selector_id.to_owned())
            .or_default();
        push_capped_pick(slot, (point, entity.to_owned()), max_count);
        self.picks.push((point, entity.to_owned()));
        Some(make_pick_action(kind, entity, point, self.picks.len()))
    }

    /// Synchronize a selector's recorded picks from a declarative `PanelValue::Selection` edit,
    /// enforcing `max_count` by keeping the most recent picks when capped.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::{Sketch3DPanelInteraction, Sketch3DPanelKind};
    /// let mut state = Sketch3DPanelInteraction::default();
    /// state.activate(Sketch3DPanelKind::SilhouetteCurve);
    /// state.set_selector_picks("faces", &["face:1".into(), "face:2".into()], Some(1));
    /// assert_eq!(state.selector_picks("faces").len(), 1);
    /// assert_eq!(state.selector_picks("faces")[0].1, "face:2");
    /// ```
    pub fn set_selector_picks(
        &mut self,
        selector_id: &str,
        refs: &[String],
        max_count: Option<usize>,
    ) {
        let existing = self
            .selector_picks
            .get(selector_id)
            .cloned()
            .unwrap_or_default();
        let capped = capped_tail(refs, max_count);
        let next = capped
            .iter()
            .map(|r| (existing_pick_point(&existing, r), r.clone()))
            .collect();
        self.selector_picks.insert(selector_id.to_owned(), next);
        self.picks = self.selector_picks.values().flatten().cloned().collect();
    }

    /// Begin a 3D Triad drag along `axis` starting from `origin`.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::{Sketch3DPanelInteraction, Sketch3DPanelKind, Sketch3DTriadAxis};
    /// let mut state = Sketch3DPanelInteraction::default();
    /// state.activate(Sketch3DPanelKind::Line);
    /// assert!(state.begin_triad_drag(Sketch3DTriadAxis::X, [0.0; 3]));
    /// ```
    pub fn begin_triad_drag(&mut self, axis: Sketch3DTriadAxis, origin: [f64; 3]) -> bool {
        if self.active_panel.is_none() {
            return false;
        }
        self.triad = Some(Sketch3DTriadDrag {
            axis,
            origin,
            current: origin,
            active: true,
        });
        true
    }

    /// Update the active 3D Triad drag cursor position and emit its constrained delta.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::{Sketch3DPanelInteraction, Sketch3DPanelKind, Sketch3DTriadAxis};
    /// let mut state = Sketch3DPanelInteraction::default();
    /// state.activate(Sketch3DPanelKind::Line);
    /// state.begin_triad_drag(Sketch3DTriadAxis::X, [0.0; 3]);
    /// assert!(state.update_triad_drag([2.0, 5.0, 0.0]).is_some());
    /// ```
    pub fn update_triad_drag(&mut self, point: [f64; 3]) -> Option<Sketch3DViewportAction> {
        let kind = self.active_panel?;
        let drag = self.triad.as_mut().filter(|d| d.active)?;
        drag.current = point;
        Some(Sketch3DViewportAction::TriadDrag {
            kind,
            axis: drag.axis,
            delta: drag.delta(),
        })
    }

    /// Finish the active 3D Triad drag and return its final constrained delta.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::{Sketch3DPanelInteraction, Sketch3DPanelKind, Sketch3DTriadAxis};
    /// let mut state = Sketch3DPanelInteraction::default();
    /// state.activate(Sketch3DPanelKind::Line);
    /// state.begin_triad_drag(Sketch3DTriadAxis::X, [0.0; 3]);
    /// state.update_triad_drag([2.0, 5.0, 0.0]);
    /// assert_eq!(state.end_triad_drag(), Some([2.0, 0.0, 0.0]));
    /// ```
    pub fn end_triad_drag(&mut self) -> Option<[f64; 3]> {
        let drag = self.triad.as_mut().filter(|d| d.active)?;
        drag.active = false;
        Some(drag.delta())
    }

    /// Commit the active 3D Sketch panel (`keep_open == true` for `Apply`, `false` for `OK`).
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::{Sketch3DPanelInteraction, Sketch3DPanelKind};
    /// let mut state = Sketch3DPanelInteraction::default();
    /// state.activate(Sketch3DPanelKind::Line);
    /// assert!(state.commit(false).is_some());
    /// assert_eq!(state.active_panel(), None);
    /// ```
    pub fn commit(&mut self, keep_open: bool) -> Option<Sketch3DViewportAction> {
        let kind = self.active_panel?;
        let picks = std::mem::take(&mut self.picks);
        self.selector_picks.clear();
        let triad_delta = self.triad.take().map_or([0.0; 3], |d| d.delta());
        if !keep_open {
            self.active_panel = None;
            self.fields.clear();
        }
        Some(Sketch3DViewportAction::Commit {
            kind,
            picks,
            triad_delta,
        })
    }

    /// Return the currently active 3D Sketch panel, if any (`state.active_panel()`).
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::{Sketch3DPanelInteraction};
    /// let state = Sketch3DPanelInteraction::default();
    /// assert_eq!(state.active_panel(), None);
    /// ```
    pub fn active_panel(&self) -> Option<Sketch3DPanelKind> {
        self.active_panel
    }

    /// Return the status-bar prompt for the active 3D Sketch panel (`state.active_prompt()`).
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::{Sketch3DPanelInteraction, Sketch3DPanelKind};
    /// let mut state = Sketch3DPanelInteraction::default();
    /// state.activate(Sketch3DPanelKind::Line);
    /// assert_eq!(state.active_prompt(), Some(Sketch3DPanelKind::Line.prompt()));
    /// ```
    pub fn active_prompt(&self) -> Option<&'static str> {
        self.active_panel.map(Sketch3DPanelKind::prompt)
    }

    /// Borrow the active or most recent 3D Triad drag state, if any.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::{Sketch3DPanelInteraction, Sketch3DPanelKind};
    /// let mut state = Sketch3DPanelInteraction::default();
    /// state.activate(Sketch3DPanelKind::Line);
    /// assert!(state.triad_drag().is_none());
    /// ```
    pub fn triad_drag(&self) -> Option<&Sketch3DTriadDrag> {
        self.triad.as_ref()
    }

    /// Borrow the accumulated viewport picks for the active 3D Sketch panel.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::{Sketch3DPanelInteraction};
    /// let state = Sketch3DPanelInteraction::default();
    /// assert!(state.picks().is_empty());
    /// ```
    pub fn picks(&self) -> &[([f64; 3], String)] {
        &self.picks
    }

    /// Borrow the picks recorded for a specific property-panel selector.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::Sketch3DPanelInteraction;
    /// let state = Sketch3DPanelInteraction::default();
    /// assert!(state.selector_picks("face").is_empty());
    /// ```
    pub fn selector_picks(&self, selector_id: &str) -> &[([f64; 3], String)] {
        self.selector_picks
            .get(selector_id)
            .map_or(&[], Vec::as_slice)
    }

    /// Borrow the full map of per-selector picks for the active 3D Sketch panel.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::Sketch3DPanelInteraction;
    /// let state = Sketch3DPanelInteraction::default();
    /// assert!(state.all_selector_picks().is_empty());
    /// ```
    pub fn all_selector_picks(&self) -> &BTreeMap<String, Vec<([f64; 3], String)>> {
        &self.selector_picks
    }
}

fn make_pick_action(
    kind: Sketch3DPanelKind,
    entity: &str,
    point: [f64; 3],
    pick_count: usize,
) -> Sketch3DViewportAction {
    Sketch3DViewportAction::Pick {
        kind,
        entity: entity.to_owned(),
        point,
        pick_count,
    }
}

fn push_capped_pick(
    slot: &mut Vec<([f64; 3], String)>,
    pick: ([f64; 3], String),
    max_count: Option<usize>,
) {
    let Some(max) = max_count.filter(|&m| m > 0) else {
        slot.push(pick);
        return;
    };
    if slot.len() >= max {
        slot.drain(0..=slot.len() - max);
    }
    slot.push(pick);
}

fn capped_tail(refs: &[String], max_count: Option<usize>) -> &[String] {
    let Some(max) = max_count.filter(|&m| m > 0) else {
        return refs;
    };
    let start = refs.len().saturating_sub(max);
    &refs[start..]
}

fn existing_pick_point(existing: &[([f64; 3], String)], target: &str) -> [f64; 3] {
    existing
        .iter()
        .find(|(_, e)| e == target)
        .map_or([0.0; 3], |(p, _)| *p)
}

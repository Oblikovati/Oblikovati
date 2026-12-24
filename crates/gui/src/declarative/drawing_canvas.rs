// SPDX-License-Identifier: GPL-2.0-only
//! Sheet-canvas hit testing and click/pick routing for declarative Drawing panels (#4301).

use super::drawing_panels::DrawingPanelKind;

/// Sheet-space bounding rectangle of one projected drawing view (mm) for canvas hit testing.
#[derive(Clone, Debug, PartialEq)]
pub struct DrawingViewHitBox {
    pub name: String,
    pub min_mm: [f64; 2],
    pub max_mm: [f64; 2],
}

impl DrawingViewHitBox {
    /// Return `true` when `sheet_mm` falls inside this view's axis-aligned sheet bounds.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::DrawingViewHitBox;
    /// let bounds = DrawingViewHitBox {
    ///     name: "Front".into(),
    ///     min_mm: [0.0, 0.0],
    ///     max_mm: [50.0, 50.0],
    /// };
    /// assert!(bounds.contains([25.0, 25.0]));
    /// ```
    pub fn contains(&self, sheet_mm: [f64; 2]) -> bool {
        sheet_mm[0] >= self.min_mm[0]
            && sheet_mm[0] <= self.max_mm[0]
            && sheet_mm[1] >= self.min_mm[1]
            && sheet_mm[1] <= self.max_mm[1]
    }
}

/// Typed canvas interaction result produced by [`DrawingCanvasInteraction`].
#[derive(Clone, Debug, PartialEq)]
pub enum DrawingCanvasAction {
    SelectView {
        view_name: String,
        sheet_mm: [f64; 2],
    },
    PlacePoint {
        kind: DrawingPanelKind,
        sheet_mm: [f64; 2],
    },
    EditView {
        view_name: String,
    },
    Cancel,
}

/// Stateful sheet-canvas interaction hook bridging clicks/picks to declarative drawing panels.
#[derive(Clone, Debug, Default)]
pub struct DrawingCanvasInteraction {
    active_panel: Option<DrawingPanelKind>,
    view_hitboxes: Vec<DrawingViewHitBox>,
    picks_mm: Vec<[f64; 2]>,
    selected_view: Option<String>,
}

impl DrawingCanvasInteraction {
    /// Activate a declarative drawing panel and clear prior canvas picks.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::{DrawingCanvasInteraction, DrawingPanelKind};
    /// let mut canvas = DrawingCanvasInteraction::default();
    /// canvas.activate(DrawingPanelKind::BaseView);
    /// assert_eq!(canvas.active_panel(), Some(DrawingPanelKind::BaseView));
    /// ```
    pub fn activate(&mut self, kind: DrawingPanelKind) {
        self.active_panel = Some(kind);
        self.picks_mm.clear();
    }

    /// Cancel the active drawing panel interaction and clear transient picks.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::{DrawingCanvasAction, DrawingCanvasInteraction};
    /// let mut canvas = DrawingCanvasInteraction::default();
    /// assert_eq!(canvas.cancel(), DrawingCanvasAction::Cancel);
    /// ```
    pub fn cancel(&mut self) -> DrawingCanvasAction {
        self.active_panel = None;
        self.picks_mm.clear();
        DrawingCanvasAction::Cancel
    }

    /// Replace the sheet-space view hitboxes used for view selection and double-click editing.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::DrawingCanvasInteraction;
    /// let mut canvas = DrawingCanvasInteraction::default();
    /// canvas.set_view_hitboxes(Vec::new());
    /// assert_eq!(canvas.selected_view(), None);
    /// ```
    pub fn set_view_hitboxes(&mut self, hitboxes: Vec<DrawingViewHitBox>) {
        self.view_hitboxes = hitboxes;
    }

    /// Return the active declarative drawing panel kind, if one is open.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::DrawingCanvasInteraction;
    /// let canvas = DrawingCanvasInteraction::default();
    /// assert_eq!(canvas.active_panel(), None);
    /// ```
    pub fn active_panel(&self) -> Option<DrawingPanelKind> {
        self.active_panel
    }

    /// Return the status-bar prompt for the active drawing panel, if one is open.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::DrawingCanvasInteraction;
    /// let canvas = DrawingCanvasInteraction::default();
    /// assert_eq!(canvas.active_prompt(), None);
    /// ```
    pub fn active_prompt(&self) -> Option<&'static str> {
        self.active_panel.map(DrawingPanelKind::canvas_prompt)
    }

    /// Return the most recently selected drawing view name, if any.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::DrawingCanvasInteraction;
    /// let canvas = DrawingCanvasInteraction::default();
    /// assert_eq!(canvas.selected_view(), None);
    /// ```
    pub fn selected_view(&self) -> Option<&str> {
        self.selected_view.as_deref()
    }

    /// Select a view of the sheet, or no view.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::DrawingCanvasInteraction;
    /// let mut canvas = DrawingCanvasInteraction::default();
    /// canvas.select(Some("Front".into()));
    /// assert_eq!(canvas.selected_view(), Some("Front"));
    /// ```
    pub fn select(&mut self, view: Option<String>) {
        self.selected_view = view;
    }

    /// Return the accumulated sheet-space pick coordinates (mm) for the active tool.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::DrawingCanvasInteraction;
    /// let canvas = DrawingCanvasInteraction::default();
    /// assert!(canvas.picks_mm().is_empty());
    /// ```
    pub fn picks_mm(&self) -> &[[f64; 2]] {
        &self.picks_mm
    }

    /// Handle a sheet-space mouse click or double-click and emit the resulting [`DrawingCanvasAction`].
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::{DrawingCanvasInteraction, DrawingPanelKind};
    /// let mut canvas = DrawingCanvasInteraction::default();
    /// canvas.activate(DrawingPanelKind::BaseView);
    /// assert!(canvas.handle_click([100.0, 100.0], false).is_some());
    /// ```
    pub fn handle_click(
        &mut self,
        sheet_mm: [f64; 2],
        double_click: bool,
    ) -> Option<DrawingCanvasAction> {
        let hit = self.hit_view_at(sheet_mm);
        if double_click {
            return self.edit_view(hit?);
        }
        if let Some(kind) = self.active_panel {
            self.picks_mm.push(sheet_mm);
            return Some(self.resolve_active_pick(kind, hit, sheet_mm));
        }
        // A click beside the views selects nothing.
        self.selected_view = None;
        Some(self.select_view(hit?, sheet_mm))
    }

    fn hit_view_at(&self, sheet_mm: [f64; 2]) -> Option<String> {
        self.view_hitboxes
            .iter()
            .find(|b| b.contains(sheet_mm))
            .map(|b| b.name.clone())
    }

    fn edit_view(&mut self, view_name: String) -> Option<DrawingCanvasAction> {
        self.selected_view = Some(view_name.clone());
        Some(DrawingCanvasAction::EditView { view_name })
    }

    fn resolve_active_pick(
        &mut self,
        kind: DrawingPanelKind,
        hit: Option<String>,
        sheet_mm: [f64; 2],
    ) -> DrawingCanvasAction {
        match hit {
            Some(view_name) => self.select_view(view_name, sheet_mm),
            None => DrawingCanvasAction::PlacePoint { kind, sheet_mm },
        }
    }

    fn select_view(&mut self, view_name: String, sheet_mm: [f64; 2]) -> DrawingCanvasAction {
        self.selected_view = Some(view_name.clone());
        DrawingCanvasAction::SelectView {
            view_name,
            sheet_mm,
        }
    }
}

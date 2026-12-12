// SPDX-License-Identifier: GPL-2.0-only
//! Thin UI-state and command-ID mapping plus sheet-canvas interaction hooks for the
//! 9 live Drawing view panels wired from `DesktopRuntime` (#4301).
//! Domain `PropertyPanelSpec` catalogs live in `oblikovati-drawing` per ADR-0048.

/// Drawing view panel kinds wired to `DesktopRuntime` sheet-canvas selection and double-click edit.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum DrawingPanelKind {
    BaseView,
    ProjectedView,
    SectionView,
    DetailView,
    AuxiliaryView,
    BreakView,
    BreakOutView,
    SliceView,
    OverlayView,
}

const DRAWING_VIEW_META: &[(DrawingPanelKind, &str, &str, &str)] = &[
    (
        DrawingPanelKind::BaseView,
        "Drawing.BaseView",
        "Drawing View",
        "Click on sheet to place Base View",
    ),
    (
        DrawingPanelKind::ProjectedView,
        "Drawing.ProjectedView",
        "Projected View",
        "Select parent view then placement location",
    ),
    (
        DrawingPanelKind::SectionView,
        "Drawing.SectionView",
        "Section View",
        "Select parent view then sketch cutting line",
    ),
    (
        DrawingPanelKind::DetailView,
        "Drawing.DetailView",
        "Detail View",
        "Select parent view then detail fence center",
    ),
    (
        DrawingPanelKind::AuxiliaryView,
        "Drawing.AuxiliaryView",
        "Auxiliary View",
        "Select parent view edge for auxiliary projection",
    ),
    (
        DrawingPanelKind::BreakView,
        "Drawing.BreakView",
        "Break",
        "Select drawing view then break start and end points",
    ),
    (
        DrawingPanelKind::BreakOutView,
        "Drawing.BreakOutView",
        "Break Out",
        "Select drawing view with closed break-out sketch",
    ),
    (
        DrawingPanelKind::SliceView,
        "Drawing.SliceView",
        "Slice",
        "Select the view to slice",
    ),
    (
        DrawingPanelKind::OverlayView,
        "Drawing.OverlayView",
        "Overlay View",
        "Select base view and positional representation",
    ),
];

const _: () = assert!(DRAWING_VIEW_META.len() == DrawingPanelKind::ALL.len());

impl DrawingPanelKind {
    /// Complete ordered list of every live Drawing view panel kind.
    pub const ALL: &'static [Self] = &[
        Self::BaseView,
        Self::ProjectedView,
        Self::SectionView,
        Self::DetailView,
        Self::AuxiliaryView,
        Self::BreakView,
        Self::BreakOutView,
        Self::SliceView,
        Self::OverlayView,
    ];

    /// Canonical command ID for this drawing view panel.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::DrawingPanelKind;
    /// assert_eq!(DrawingPanelKind::BaseView.command_id(), "Drawing.BaseView");
    /// ```
    pub const fn command_id(self) -> &'static str {
        DRAWING_VIEW_META[self as usize].1
    }

    /// Resolve a canonical command ID back into its [`DrawingPanelKind`].
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::DrawingPanelKind;
    /// assert_eq!(
    ///     DrawingPanelKind::from_command_id("Drawing.BaseView"),
    ///     Some(DrawingPanelKind::BaseView)
    /// );
    /// ```
    pub fn from_command_id(id: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|k| k.command_id() == id)
    }

    /// Human-readable panel title displayed in the docked `Properties` panel and AccessKit tree.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::DrawingPanelKind;
    /// assert_eq!(DrawingPanelKind::BaseView.title(), "Drawing View");
    /// ```
    pub const fn title(self) -> &'static str {
        DRAWING_VIEW_META[self as usize].2
    }

    /// Status-bar and AccessKit prompt shown while the panel awaits sheet-canvas picks.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::DrawingPanelKind;
    /// assert!(!DrawingPanelKind::BaseView.canvas_prompt().is_empty());
    /// ```
    pub const fn canvas_prompt(self) -> &'static str {
        DRAWING_VIEW_META[self as usize].3
    }
}

pub use super::drawing_canvas::{DrawingCanvasAction, DrawingCanvasInteraction, DrawingViewHitBox};

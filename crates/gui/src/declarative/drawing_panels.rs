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
    Sheet,
    Dimension,
    Table,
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
    (
        DrawingPanelKind::Sheet,
        "Drawing.AddSheet",
        "Edit Sheet",
        "Configure drawing sheet name, size, and orientation",
    ),
    (
        DrawingPanelKind::Dimension,
        "Drawing.GeneralDimension",
        "Edit Dimension",
        "Select model or sketch geometry to place dimension",
    ),
    (
        DrawingPanelKind::Table,
        "Drawing.GeneralTable",
        "General Table",
        "Click on sheet to place table",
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
        Self::Sheet,
        Self::Dimension,
        Self::Table,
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

    /// Build a declarative fallback [`oblikovati_command_core::PropertyPanelSpec`] when the
    /// workspace REPL has no registered vertical slice for this drawing panel kind yet.
    ///
    /// # Example
    /// ```
    /// use oblikovati_command_core::ToolLaunchMode;
    /// use oblikovati_gui::DrawingPanelKind;
    /// let spec = DrawingPanelKind::Sheet.default_panel_spec(ToolLaunchMode::Create);
    /// assert!(!spec.sections.is_empty());
    /// ```
    pub fn default_panel_spec(
        self,
        mode: oblikovati_command_core::ToolLaunchMode,
    ) -> oblikovati_command_core::PropertyPanelSpec {
        let title = match mode {
            oblikovati_command_core::ToolLaunchMode::Create => self.title().to_owned(),
            oblikovati_command_core::ToolLaunchMode::Edit { .. } => {
                if self.title().starts_with("Edit ") {
                    self.title().to_owned()
                } else {
                    format!("Edit {}", self.title())
                }
            }
        };
        let mut spec = oblikovati_command_core::PropertyPanelSpec::new(self.command_id(), title);
        if let Some(section) = default_non_view_section(self) {
            spec.sections.push(section);
        }
        spec
    }
}

fn default_non_view_section(
    kind: DrawingPanelKind,
) -> Option<oblikovati_command_core::PanelSection> {
    let (id, title, controls) = match kind {
        DrawingPanelKind::Sheet => ("sheet", "Sheet", sheet_controls()),
        DrawingPanelKind::Dimension => ("dimension", "Dimension", dimension_controls()),
        DrawingPanelKind::Table => ("table", "General Table", table_controls()),
        _ => return None,
    };
    Some(oblikovati_command_core::PanelSection {
        id: id.into(),
        title: title.into(),
        collapsed: false,
        controls,
    })
}

fn panel_text(
    id: &str,
    label: &str,
    value: &str,
    required: bool,
) -> oblikovati_command_core::PanelControlSpec {
    oblikovati_command_core::PanelControlSpec::TextInput {
        id: id.into(),
        label: label.into(),
        value: value.into(),
        required,
    }
}

fn panel_choice(
    id: &str,
    label: &str,
    options: &[&str],
    selected: &str,
    radio: bool,
) -> oblikovati_command_core::PanelControlSpec {
    oblikovati_command_core::PanelControlSpec::EnumChoice {
        id: id.into(),
        label: label.into(),
        options: options.iter().map(|&s| s.into()).collect(),
        selected: selected.into(),
        radio,
    }
}

fn sheet_controls() -> Vec<oblikovati_command_core::PanelControlSpec> {
    vec![
        panel_text("name", "Name", "Sheet:1", true),
        panel_choice("size", "Size", &["A4", "A3", "A2", "A1", "A0"], "A3", false),
        panel_choice(
            "orientation",
            "Orientation",
            &["Landscape", "Portrait"],
            "Landscape",
            true,
        ),
    ]
}

fn dimension_controls() -> Vec<oblikovati_command_core::PanelControlSpec> {
    vec![
        panel_text("text", "Dimension Text", "<<>>", false),
        panel_choice(
            "precision",
            "Primary Unit",
            DIMENSION_PRECISIONS,
            "0.12",
            false,
        ),
        panel_choice(
            "tolerance",
            "Tolerance Method",
            DIMENSION_TOLERANCE_METHODS,
            "Default",
            false,
        ),
        hide_dimension_value_toggle(),
    ]
}

const DIMENSION_PRECISIONS: &[&str] = &["0", "0.1", "0.12", "0.123"];
const DIMENSION_TOLERANCE_METHODS: &[&str] =
    &["Default", "Basic", "Reference", "Deviation", "MAX", "MIN"];

fn hide_dimension_value_toggle() -> oblikovati_command_core::PanelControlSpec {
    oblikovati_command_core::PanelControlSpec::Toggle {
        id: "hide_value".into(),
        label: "Hide Dimension Value".into(),
        checked: false,
    }
}

fn table_controls() -> Vec<oblikovati_command_core::PanelControlSpec> {
    vec![
        panel_text("title", "Title", "TABLE", false),
        panel_choice(
            "heading",
            "Heading",
            &["Top", "Bottom", "No Heading"],
            "Top",
            false,
        ),
        panel_text("columns", "Columns", "4", true),
        panel_text("rows", "Rows", "4", true),
    ]
}

pub use super::drawing_canvas::{DrawingCanvasAction, DrawingCanvasInteraction, DrawingViewHitBox};

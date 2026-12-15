// SPDX-License-Identifier: GPL-2.0-only
//! Declarative `oblikovati-command-core` `PropertyPanelSpec` definitions and sheet-canvas
//! interaction hooks for Drawing views, sheets, dimensions, annotations, and tables (#4301).

use oblikovati_command_core::{
    PanelControlSpec, PanelSection, PropertyPanelSpec, SelectorKind, ToolLaunchMode,
};
use oblikovati_foundation::Dimension;

/// Exhaustive catalog of Wave 1 declarative Drawing panels rendered by [`super::GenericPropertyPanel`].
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum DrawingPanelKind {
    BaseView,
    ProjectedView,
    SectionView,
    DetailView,
    AuxiliaryView,
    BreakView,
    BreakOutView,
    CropView,
    SliceView,
    OverlayView,
    EditSheet,
    CreateSheetFormat,
    GeneralDimension,
    BaselineDimension,
    OrdinateDimension,
    GeneralTable,
    LeaderText,
    TextNote,
}

impl DrawingPanelKind {
    /// Complete ordered list of every declarative Drawing panel kind.
    pub const ALL: &'static [Self] = &[
        Self::BaseView,
        Self::ProjectedView,
        Self::SectionView,
        Self::DetailView,
        Self::AuxiliaryView,
        Self::BreakView,
        Self::BreakOutView,
        Self::CropView,
        Self::SliceView,
        Self::OverlayView,
        Self::EditSheet,
        Self::CreateSheetFormat,
        Self::GeneralDimension,
        Self::BaselineDimension,
        Self::OrdinateDimension,
        Self::GeneralTable,
        Self::LeaderText,
        Self::TextNote,
    ];

    /// Canonical command ID for this drawing panel.
    pub const fn command_id(self) -> &'static str {
        match self {
            Self::BaseView => "Drawing.BaseView",
            Self::ProjectedView => "Drawing.ProjectedView",
            Self::SectionView => "Drawing.SectionView",
            Self::DetailView => "Drawing.DetailView",
            Self::AuxiliaryView => "Drawing.AuxiliaryView",
            Self::BreakView => "Drawing.BreakView",
            Self::BreakOutView => "Drawing.BreakOutView",
            Self::CropView => "Drawing.CropView",
            Self::SliceView => "Drawing.SliceView",
            Self::OverlayView => "Drawing.OverlayView",
            Self::EditSheet => "Drawing.EditSheet",
            Self::CreateSheetFormat => "Drawing.CreateSheetFormat",
            Self::GeneralDimension => "Drawing.GeneralDimension",
            Self::BaselineDimension => "Drawing.BaselineDimension",
            Self::OrdinateDimension => "Drawing.OrdinateDimension",
            Self::GeneralTable => "Drawing.GeneralTable",
            Self::LeaderText => "Drawing.LeaderText",
            Self::TextNote => "Drawing.TextNote",
        }
    }

    /// Resolve a canonical command ID back into its [`DrawingPanelKind`].
    pub fn from_command_id(id: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|k| k.command_id() == id)
    }

    /// Human-readable panel title displayed in the docked `Properties` panel and AccessKit tree.
    pub const fn title(self) -> &'static str {
        match self {
            Self::BaseView => "Drawing View",
            Self::ProjectedView => "Projected View",
            Self::SectionView => "Section View",
            Self::DetailView => "Detail View",
            Self::AuxiliaryView => "Auxiliary View",
            Self::BreakView => "Break",
            Self::BreakOutView => "Break Out",
            Self::CropView => "Crop",
            Self::SliceView => "Slice",
            Self::OverlayView => "Overlay View",
            Self::EditSheet => "Edit Sheet",
            Self::CreateSheetFormat => "Create Sheet Format",
            Self::GeneralDimension => "Edit Dimension",
            Self::BaselineDimension => "Baseline Dimension",
            Self::OrdinateDimension => "Ordinate Dimension",
            Self::GeneralTable => "General Table",
            Self::LeaderText => "Leader Text",
            Self::TextNote => "Format Text",
        }
    }

    /// Status-bar and AccessKit prompt shown while the panel awaits sheet-canvas picks.
    pub const fn canvas_prompt(self) -> &'static str {
        match self {
            Self::BaseView => "Click on sheet to place Base View",
            Self::ProjectedView => "Select parent view then placement location",
            Self::SectionView => "Select parent view then sketch cutting line",
            Self::DetailView => "Select parent view then detail fence center",
            Self::AuxiliaryView => "Select parent view edge for auxiliary projection",
            Self::BreakView => "Select drawing view then break start and end points",
            Self::BreakOutView => "Select drawing view with closed break-out sketch",
            Self::CropView => "Select drawing view and crop boundary",
            Self::SliceView => "Select the view to slice",
            Self::OverlayView => "Select base view and positional representation",
            Self::EditSheet => "Configure sheet paper size, orientation, and numbering",
            Self::CreateSheetFormat => "Enter name for reusable sheet format",
            Self::GeneralDimension => "Select drawing geometry to place dimension",
            Self::BaselineDimension => "Select baseline origin then target geometry",
            Self::OrdinateDimension => "Select ordinate origin then feature points",
            Self::GeneralTable => "Configure table columns, rows, or CSV source",
            Self::LeaderText => "Click leader start point then note placement",
            Self::TextNote => "Click anchor point on sheet to place text note",
        }
    }

    /// Build the canonical [`PropertyPanelSpec`] rendered by [`super::GenericPropertyPanel`].
    pub fn panel_spec(self, mode: ToolLaunchMode) -> PropertyPanelSpec {
        let title = match mode {
            ToolLaunchMode::Create => self.title().to_owned(),
            ToolLaunchMode::Edit { .. } => format!("Edit {}", self.title()),
        };
        let mut spec = PropertyPanelSpec::new(self.command_id(), title);
        spec.sections = build_sections(self);
        spec
    }
}

fn build_sections(kind: DrawingPanelKind) -> Vec<PanelSection> {
    match kind {
        DrawingPanelKind::BaseView => vec![section(
            "base_view",
            "Component",
            vec![
                choice(
                    "orientation",
                    "Orientation",
                    &["Front", "Top", "Right", "Iso"],
                    "Front",
                ),
                choice(
                    "style",
                    "Style",
                    &["Hidden Line", "Hidden Line Removed", "Shaded"],
                    "Hidden Line",
                ),
                quantity("scale", "Scale", Dimension::Unitless, "1"),
                toggle("show_label", "Toggle label visibility", true),
            ],
        )],
        DrawingPanelKind::ProjectedView
        | DrawingPanelKind::SectionView
        | DrawingPanelKind::DetailView
        | DrawingPanelKind::AuxiliaryView => vec![section(
            "derived_view",
            "View Geometry",
            vec![
                selector("parent", "Parent View", SelectorKind::AnyEntity, 1, Some(1)),
                quantity("scale", "Scale", Dimension::Unitless, "1"),
                text("identifier", "View Identifier", "A", true),
            ],
        )],
        DrawingPanelKind::BreakView
        | DrawingPanelKind::BreakOutView
        | DrawingPanelKind::CropView
        | DrawingPanelKind::SliceView
        | DrawingPanelKind::OverlayView => vec![section(
            "view_modifier",
            "View Modifier",
            vec![
                selector("view", "Target View", SelectorKind::AnyEntity, 1, Some(1)),
                selector(
                    "sketch",
                    "Select Sketch",
                    SelectorKind::AnyEntity,
                    0,
                    Some(1),
                ),
                toggle("slice_whole_part", "Slice The Whole Part", false),
            ],
        )],
        DrawingPanelKind::EditSheet => vec![section(
            "sheet",
            "Sheet Properties",
            vec![
                text("name", "Name", "Sheet:1", true),
                choice(
                    "size",
                    "Size",
                    &["A4", "A3", "A2", "A1", "A0", "Custom"],
                    "A3",
                ),
                choice(
                    "orientation",
                    "Orientation",
                    &["Landscape", "Portrait"],
                    "Landscape",
                ),
                toggle("exclude_count", "Exclude from count", false),
            ],
        )],
        DrawingPanelKind::CreateSheetFormat => vec![section(
            "sheet_format",
            "Sheet Format",
            vec![text("format_name", "Name", "Format 1", true)],
        )],
        DrawingPanelKind::GeneralDimension
        | DrawingPanelKind::BaselineDimension
        | DrawingPanelKind::OrdinateDimension => vec![section(
            "dimension",
            "Dimension & Tolerance",
            vec![
                selector("geometry", "Geometry", SelectorKind::AnyEntity, 1, None),
                choice(
                    "tolerance_method",
                    "Tolerance Method",
                    &["Default", "Symmetric", "Deviation", "Basic"],
                    "Default",
                ),
                toggle("inspection", "Inspection Dimension", false),
                text("prefix", "Prefix", "", false),
            ],
        )],
        DrawingPanelKind::GeneralTable => vec![section(
            "table",
            "Table Layout",
            vec![
                text("title", "Title", "Table", true),
                quantity("columns", "Columns", Dimension::Unitless, "3"),
                quantity("rows", "Rows", Dimension::Unitless, "4"),
                choice(
                    "rotation",
                    "Rotation",
                    &["0 deg", "90 deg", "180 deg", "270 deg"],
                    "0 deg",
                ),
            ],
        )],
        DrawingPanelKind::LeaderText | DrawingPanelKind::TextNote => vec![section(
            "note",
            "Text",
            vec![
                selector("anchor", "Anchor", SelectorKind::AnyEntity, 1, Some(2)),
                text("content", "Text", "Note", true),
            ],
        )],
    }
}

fn section(id: &str, title: &str, controls: Vec<PanelControlSpec>) -> PanelSection {
    PanelSection {
        id: id.into(),
        title: title.into(),
        collapsed: false,
        controls,
    }
}

fn selector(
    id: &str,
    label: &str,
    kind: SelectorKind,
    min_count: usize,
    max_count: Option<usize>,
) -> PanelControlSpec {
    PanelControlSpec::Selector {
        id: id.into(),
        label: label.into(),
        kind,
        min_count,
        max_count,
        selected_count: 0,
    }
}

fn choice(id: &str, label: &str, options: &[&str], selected: &str) -> PanelControlSpec {
    PanelControlSpec::EnumChoice {
        id: id.into(),
        label: label.into(),
        options: options.iter().map(|s| (*s).to_owned()).collect(),
        selected: selected.into(),
        radio: false,
    }
}

fn quantity(id: &str, label: &str, dimension: Dimension, expression: &str) -> PanelControlSpec {
    PanelControlSpec::QuantityInput {
        id: id.into(),
        label: label.into(),
        dimension,
        expression: expression.into(),
        parameter_menu: true,
    }
}

fn toggle(id: &str, label: &str, checked: bool) -> PanelControlSpec {
    PanelControlSpec::Toggle {
        id: id.into(),
        label: label.into(),
        checked,
    }
}

fn text(id: &str, label: &str, value: &str, required: bool) -> PanelControlSpec {
    PanelControlSpec::TextInput {
        id: id.into(),
        label: label.into(),
        value: value.into(),
        required,
    }
}

/// Sheet-space bounding rectangle of one projected drawing view (mm) for canvas hit testing.
#[derive(Clone, Debug, PartialEq)]
pub struct DrawingViewHitBox {
    pub name: String,
    pub min_mm: [f64; 2],
    pub max_mm: [f64; 2],
}

impl DrawingViewHitBox {
    /// Return `true` when `sheet_mm` falls inside this view's axis-aligned sheet bounds.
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
    pub fn activate(&mut self, kind: DrawingPanelKind) {
        self.active_panel = Some(kind);
        self.picks_mm.clear();
    }

    /// Cancel the active drawing panel interaction and clear transient picks.
    pub fn cancel(&mut self) -> DrawingCanvasAction {
        self.active_panel = None;
        self.picks_mm.clear();
        DrawingCanvasAction::Cancel
    }

    /// Replace the sheet-space view hitboxes used for view selection and double-click editing.
    pub fn set_view_hitboxes(&mut self, hitboxes: Vec<DrawingViewHitBox>) {
        self.view_hitboxes = hitboxes;
    }

    pub fn active_panel(&self) -> Option<DrawingPanelKind> {
        self.active_panel
    }

    pub fn active_prompt(&self) -> Option<&'static str> {
        self.active_panel.map(DrawingPanelKind::canvas_prompt)
    }

    pub fn selected_view(&self) -> Option<&str> {
        self.selected_view.as_deref()
    }

    pub fn picks_mm(&self) -> &[[f64; 2]] {
        &self.picks_mm
    }

    /// Handle a sheet-space mouse click or double-click and emit the resulting [`DrawingCanvasAction`].
    pub fn handle_click(
        &mut self,
        sheet_mm: [f64; 2],
        double_click: bool,
    ) -> Option<DrawingCanvasAction> {
        let hit = self
            .view_hitboxes
            .iter()
            .find(|b| b.contains(sheet_mm))
            .map(|b| b.name.clone());
        if double_click {
            let view_name = hit?;
            self.selected_view = Some(view_name.clone());
            return Some(DrawingCanvasAction::EditView { view_name });
        }
        if let Some(kind) = self.active_panel {
            self.picks_mm.push(sheet_mm);
            if let Some(view_name) = hit {
                self.selected_view = Some(view_name.clone());
                return Some(DrawingCanvasAction::SelectView {
                    view_name,
                    sheet_mm,
                });
            }
            return Some(DrawingCanvasAction::PlacePoint { kind, sheet_mm });
        }
        let view_name = hit?;
        self.selected_view = Some(view_name.clone());
        Some(DrawingCanvasAction::SelectView {
            view_name,
            sheet_mm,
        })
    }
}

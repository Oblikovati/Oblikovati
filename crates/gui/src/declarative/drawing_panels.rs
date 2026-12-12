// SPDX-License-Identifier: GPL-2.0-only
//! Declarative `oblikovati-command-core` `PropertyPanelSpec` definitions and sheet-canvas
//! interaction hooks for Drawing views, sheets, dimensions, annotations, and tables (#4301).

use super::property_panel::blueprint::{
    SectionBlueprint, chc, materialize_sections, qty, sec, sel, tog, txt,
};
use oblikovati_command_core::{PanelSection, PropertyPanelSpec, SelectorKind, ToolLaunchMode};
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

const DRAWING_META: &[(DrawingPanelKind, &str, &str, &str)] = &[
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
        DrawingPanelKind::CropView,
        "Drawing.CropView",
        "Crop",
        "Select drawing view and crop boundary",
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
        DrawingPanelKind::EditSheet,
        "Drawing.EditSheet",
        "Edit Sheet",
        "Configure sheet paper size, orientation, and numbering",
    ),
    (
        DrawingPanelKind::CreateSheetFormat,
        "Drawing.CreateSheetFormat",
        "Create Sheet Format",
        "Enter name for reusable sheet format",
    ),
    (
        DrawingPanelKind::GeneralDimension,
        "Drawing.GeneralDimension",
        "Edit Dimension",
        "Select drawing geometry to place dimension",
    ),
    (
        DrawingPanelKind::BaselineDimension,
        "Drawing.BaselineDimension",
        "Baseline Dimension",
        "Select baseline origin then target geometry",
    ),
    (
        DrawingPanelKind::OrdinateDimension,
        "Drawing.OrdinateDimension",
        "Ordinate Dimension",
        "Select ordinate origin then feature points",
    ),
    (
        DrawingPanelKind::GeneralTable,
        "Drawing.GeneralTable",
        "General Table",
        "Configure table columns, rows, or CSV source",
    ),
    (
        DrawingPanelKind::LeaderText,
        "Drawing.LeaderText",
        "Leader Text",
        "Click leader start point then note placement",
    ),
    (
        DrawingPanelKind::TextNote,
        "Drawing.TextNote",
        "Format Text",
        "Click anchor point on sheet to place text note",
    ),
];

const _: () = assert!(DRAWING_META.len() == DrawingPanelKind::ALL.len());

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
    ///
    /// # Example
    /// ```ignore
    /// assert_eq!(DrawingPanelKind::BaseView.command_id(), "Drawing.BaseView");
    /// ```
    pub const fn command_id(self) -> &'static str {
        DRAWING_META[self as usize].1
    }

    /// Resolve a canonical command ID back into its [`DrawingPanelKind`].
    ///
    /// # Example
    /// ```ignore
    /// assert_eq!(DrawingPanelKind::from_command_id("Drawing.BaseView"), Some(DrawingPanelKind::BaseView));
    /// ```
    pub fn from_command_id(id: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|k| k.command_id() == id)
    }

    /// Human-readable panel title displayed in the docked `Properties` panel and AccessKit tree.
    ///
    /// # Example
    /// ```ignore
    /// assert_eq!(DrawingPanelKind::BaseView.title(), "Drawing View");
    /// ```
    pub const fn title(self) -> &'static str {
        DRAWING_META[self as usize].2
    }

    /// Status-bar and AccessKit prompt shown while the panel awaits sheet-canvas picks.
    ///
    /// # Example
    /// ```ignore
    /// assert!(!DrawingPanelKind::BaseView.canvas_prompt().is_empty());
    /// ```
    pub const fn canvas_prompt(self) -> &'static str {
        DRAWING_META[self as usize].3
    }

    /// Build the canonical [`PropertyPanelSpec`] rendered by [`super::GenericPropertyPanel`].
    ///
    /// # Example
    /// ```ignore
    /// let spec = DrawingPanelKind::BaseView.panel_spec(ToolLaunchMode::Create);
    /// assert_eq!(spec.command_id, "Drawing.BaseView");
    /// ```
    pub fn panel_spec(self, mode: ToolLaunchMode) -> PropertyPanelSpec {
        let title = super::property_panel::panel_title(&mode, self.title());
        let mut spec = PropertyPanelSpec::new(self.command_id(), title);
        spec.sections = build_sections(self);
        spec
    }
}

const BASE_VIEW_SECTIONS: &[SectionBlueprint] = &[sec(
    "base_view",
    "Component",
    &[
        chc(
            "orientation",
            "Orientation",
            &["Front", "Top", "Right", "Iso"],
            "Front",
        ),
        chc(
            "style",
            "Style",
            &["Hidden Line", "Hidden Line Removed", "Shaded"],
            "Hidden Line",
        ),
        qty("scale", "Scale", Dimension::Unitless, "1"),
        tog("show_label", "Toggle label visibility", true),
    ],
)];

const DERIVED_VIEW_SECTIONS: &[SectionBlueprint] = &[sec(
    "derived_view",
    "View Geometry",
    &[
        sel("parent", "Parent View", SelectorKind::AnyEntity, 1, Some(1)),
        qty("scale", "Scale", Dimension::Unitless, "1"),
        txt("identifier", "View Identifier", "A", true),
    ],
)];

const VIEW_MODIFIER_SECTIONS: &[SectionBlueprint] = &[sec(
    "view_modifier",
    "View Modifier",
    &[
        sel("view", "Target View", SelectorKind::AnyEntity, 1, Some(1)),
        sel(
            "sketch",
            "Select Sketch",
            SelectorKind::AnyEntity,
            0,
            Some(1),
        ),
        tog("slice_whole_part", "Slice The Whole Part", false),
    ],
)];

const EDIT_SHEET_SECTIONS: &[SectionBlueprint] = &[sec(
    "sheet",
    "Sheet Properties",
    &[
        txt("name", "Name", "Sheet:1", true),
        chc(
            "size",
            "Size",
            &["A4", "A3", "A2", "A1", "A0", "Custom"],
            "A3",
        ),
        chc(
            "orientation",
            "Orientation",
            &["Landscape", "Portrait"],
            "Landscape",
        ),
        tog("exclude_count", "Exclude from count", false),
    ],
)];

const SHEET_FORMAT_SECTIONS: &[SectionBlueprint] = &[sec(
    "sheet_format",
    "Sheet Format",
    &[txt("format_name", "Name", "Format 1", true)],
)];

const DIMENSION_SECTIONS: &[SectionBlueprint] = &[sec(
    "dimension",
    "Dimension & Tolerance",
    &[
        sel("geometry", "Geometry", SelectorKind::AnyEntity, 1, None),
        chc(
            "tolerance_method",
            "Tolerance Method",
            &["Default", "Symmetric", "Deviation", "Basic"],
            "Default",
        ),
        tog("inspection", "Inspection Dimension", false),
        txt("prefix", "Prefix", "", false),
    ],
)];

const TABLE_SECTIONS: &[SectionBlueprint] = &[sec(
    "table",
    "Table Layout",
    &[
        txt("title", "Title", "Table", true),
        qty("columns", "Columns", Dimension::Unitless, "3"),
        qty("rows", "Rows", Dimension::Unitless, "4"),
        chc(
            "rotation",
            "Rotation",
            &["0 deg", "90 deg", "180 deg", "270 deg"],
            "0 deg",
        ),
    ],
)];

const NOTE_SECTIONS: &[SectionBlueprint] = &[sec(
    "note",
    "Text",
    &[
        sel("anchor", "Anchor", SelectorKind::AnyEntity, 1, Some(2)),
        txt("content", "Text", "Note", true),
    ],
)];

fn section_blueprints(kind: DrawingPanelKind) -> &'static [SectionBlueprint] {
    use DrawingPanelKind as K;
    match kind {
        K::BaseView => BASE_VIEW_SECTIONS,
        K::ProjectedView | K::SectionView | K::DetailView | K::AuxiliaryView => {
            DERIVED_VIEW_SECTIONS
        }
        K::BreakView | K::BreakOutView | K::CropView | K::SliceView | K::OverlayView => {
            VIEW_MODIFIER_SECTIONS
        }
        K::EditSheet => EDIT_SHEET_SECTIONS,
        K::CreateSheetFormat => SHEET_FORMAT_SECTIONS,
        K::GeneralDimension | K::BaselineDimension | K::OrdinateDimension => DIMENSION_SECTIONS,
        K::GeneralTable => TABLE_SECTIONS,
        K::LeaderText | K::TextNote => NOTE_SECTIONS,
    }
}

fn build_sections(kind: DrawingPanelKind) -> Vec<PanelSection> {
    materialize_sections(section_blueprints(kind))
}

pub use super::drawing_canvas::{DrawingCanvasAction, DrawingCanvasInteraction, DrawingViewHitBox};

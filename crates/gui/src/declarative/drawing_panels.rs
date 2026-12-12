// SPDX-License-Identifier: GPL-2.0-only
//! Declarative `oblikovati-command-core` `PropertyPanelSpec` bridge and sheet-canvas
//! interaction hooks for the 9 live Drawing view panels wired from `DesktopRuntime` (#4301).

use oblikovati_command_core::{
    PanelControlSpec, PanelSection, PropertyPanelSpec, SelectorKind, ToolLaunchMode,
};
use oblikovati_foundation::Dimension;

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

    /// Build the canonical [`PropertyPanelSpec`] rendered by [`super::GenericPropertyPanel`].
    ///
    /// # Example
    /// ```
    /// use oblikovati_command_core::ToolLaunchMode;
    /// use oblikovati_gui::DrawingPanelKind;
    /// let spec = DrawingPanelKind::BaseView.panel_spec(ToolLaunchMode::Create);
    /// assert_eq!(spec.command_id, "Drawing.BaseView");
    /// ```
    pub fn panel_spec(self, mode: ToolLaunchMode) -> PropertyPanelSpec {
        let title = super::property_panel::panel_title(&mode, self.title());
        let mut spec = PropertyPanelSpec::new(self.command_id(), title);
        spec.sections = vec![build_view_section(self)];
        spec
    }
}

fn build_view_section(kind: DrawingPanelKind) -> PanelSection {
    use DrawingPanelKind as K;
    match kind {
        K::BaseView => base_view_section(),
        K::ProjectedView | K::SectionView | K::DetailView | K::AuxiliaryView => {
            derived_view_section()
        }
        K::BreakView | K::BreakOutView | K::SliceView | K::OverlayView => view_modifier_section(),
    }
}

fn base_view_section() -> PanelSection {
    let controls = vec![
        choice_control(
            "orientation",
            "Orientation",
            &["Front", "Top", "Right", "Iso"],
            "Front",
        ),
        choice_control(
            "style",
            "Style",
            &["Hidden Line", "Hidden Line Removed", "Shaded"],
            "Hidden Line",
        ),
        quantity_control("scale", "Scale", "1"),
        toggle_control("show_label", "Toggle label visibility", true),
    ];
    section("base_view", "Component", controls)
}

fn derived_view_section() -> PanelSection {
    let controls = vec![
        selector_control("parent", "Parent View", 1),
        quantity_control("scale", "Scale", "1"),
        text_control("identifier", "View Identifier", "A"),
    ];
    section("derived_view", "View Geometry", controls)
}

fn view_modifier_section() -> PanelSection {
    let controls = vec![
        selector_control("view", "Target View", 1),
        selector_control("sketch", "Select Sketch", 0),
        toggle_control("slice_whole_part", "Slice The Whole Part", false),
    ];
    section("view_modifier", "View Modifier", controls)
}

fn section(id: &str, title: &str, controls: Vec<PanelControlSpec>) -> PanelSection {
    PanelSection {
        id: id.into(),
        title: title.into(),
        collapsed: false,
        controls,
    }
}

fn selector_control(id: &str, label: &str, min_count: usize) -> PanelControlSpec {
    PanelControlSpec::Selector {
        id: id.into(),
        label: label.into(),
        kind: SelectorKind::AnyEntity,
        min_count,
        max_count: Some(1),
        selected_count: 0,
    }
}

fn quantity_control(id: &str, label: &str, expr: &str) -> PanelControlSpec {
    PanelControlSpec::QuantityInput {
        id: id.into(),
        label: label.into(),
        dimension: Dimension::Unitless,
        expression: expr.into(),
        parameter_menu: true,
    }
}

fn choice_control(id: &str, label: &str, options: &[&str], selected: &str) -> PanelControlSpec {
    PanelControlSpec::EnumChoice {
        id: id.into(),
        label: label.into(),
        options: options.iter().map(|s| (*s).to_owned()).collect(),
        selected: selected.into(),
        radio: false,
    }
}

fn toggle_control(id: &str, label: &str, checked: bool) -> PanelControlSpec {
    PanelControlSpec::Toggle {
        id: id.into(),
        label: label.into(),
        checked,
    }
}

fn text_control(id: &str, label: &str, value: &str) -> PanelControlSpec {
    PanelControlSpec::TextInput {
        id: id.into(),
        label: label.into(),
        value: value.into(),
        required: true,
    }
}

pub use super::drawing_canvas::{DrawingCanvasAction, DrawingCanvasInteraction, DrawingViewHitBox};

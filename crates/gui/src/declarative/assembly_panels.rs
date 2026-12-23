// SPDX-License-Identifier: GPL-2.0-only
//! Declarative Assembly property panel catalog and viewport pick interaction hooks
//! wired from `DesktopRuntime` (#4302).

use super::assembly_panel_specs::{
    build_assembly_panel_spec, constraint_geometry, constraint_offset_defaults,
    constraint_sections_for_type,
};
use oblikovati_command_core::{PropertyPanelSpec, SelectorKind, ToolLaunchMode};
use oblikovati_foundation::Dimension;
use std::collections::BTreeMap;

/// Declarative Assembly property panel kinds wired to `DesktopRuntime` launch, viewport picks,
/// and commit/cancel lifecycle (#4302).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum AssemblyPanelKind {
    Place,
    Constraint,
    Joint,
    Pattern,
    Mirror,
    Copy,
    Bom,
    FreeMove,
    FreeRotate,
    Replace,
    Shrinkwrap,
    InPlaceEdit,
    Simplify,
    ExpressMode,
}

const ASSEMBLY_PANEL_META: &[(AssemblyPanelKind, &str, &str, &str)] = &[
    (
        AssemblyPanelKind::Place,
        "Assembly.Place",
        "Place Component",
        "Select component file and click viewport to place",
    ),
    (
        AssemblyPanelKind::Constraint,
        "Assembly.Constraint",
        "Place Constraint",
        "Select two component geometries to constrain",
    ),
    (
        AssemblyPanelKind::Joint,
        "Assembly.Joint",
        "Place Joint",
        "Select first and second joint origins",
    ),
    (
        AssemblyPanelKind::Pattern,
        "Assembly.Pattern",
        "Pattern Component",
        "Select component occurrences and pattern direction",
    ),
    (
        AssemblyPanelKind::Mirror,
        "Assembly.Mirror",
        "Mirror Components",
        "Select components and mirror plane",
    ),
    (
        AssemblyPanelKind::Copy,
        "Assembly.Copy",
        "Copy Components",
        "Select components to copy",
    ),
    (
        AssemblyPanelKind::Bom,
        "Assembly.BOM",
        "Bill of Materials",
        "Inspect and configure Bill of Materials structure",
    ),
    (
        AssemblyPanelKind::FreeMove,
        "Assembly.FreeMove",
        "Free Move",
        "Select occurrence and drag to reposition",
    ),
    (
        AssemblyPanelKind::FreeRotate,
        "Assembly.FreeRotate",
        "Free Rotate",
        "Select occurrence and drag to rotate",
    ),
    (
        AssemblyPanelKind::Replace,
        "Assembly.Replace",
        "Replace Component",
        "Select occurrence and replacement component",
    ),
    (
        AssemblyPanelKind::Shrinkwrap,
        "Assembly.Shrinkwrap",
        "Shrinkwrap",
        "Select components to include in shrinkwrap envelope",
    ),
    (
        AssemblyPanelKind::InPlaceEdit,
        "Assembly.InPlaceEdit",
        "In-Place Edit",
        "Select component to edit in place or return to parent",
    ),
    (
        AssemblyPanelKind::Simplify,
        "Assembly.Simplify",
        "Simplify Assembly",
        "Configure envelope, feature removal, and output options",
    ),
    (
        AssemblyPanelKind::ExpressMode,
        "Assembly.ExpressMode",
        "Express Mode",
        "Configure express view threshold and full load options",
    ),
];

const _: () = assert!(ASSEMBLY_PANEL_META.len() == AssemblyPanelKind::ALL.len());

impl AssemblyPanelKind {
    /// Complete ordered list of every declarative Assembly property panel kind.
    pub const ALL: &'static [Self] = &[
        Self::Place,
        Self::Constraint,
        Self::Joint,
        Self::Pattern,
        Self::Mirror,
        Self::Copy,
        Self::Bom,
        Self::FreeMove,
        Self::FreeRotate,
        Self::Replace,
        Self::Shrinkwrap,
        Self::InPlaceEdit,
        Self::Simplify,
        Self::ExpressMode,
    ];

    /// Canonical command ID for this assembly panel.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::AssemblyPanelKind;
    /// assert_eq!(AssemblyPanelKind::Constraint.command_id(), "Assembly.Constraint");
    /// ```
    pub const fn command_id(self) -> &'static str {
        ASSEMBLY_PANEL_META[self as usize].1
    }

    /// Resolve a canonical command ID back into its [`AssemblyPanelKind`].
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::AssemblyPanelKind;
    /// assert_eq!(
    ///     AssemblyPanelKind::from_command_id("Assembly.BOM"),
    ///     Some(AssemblyPanelKind::Bom)
    /// );
    /// ```
    pub fn from_command_id(id: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|k| k.command_id() == id)
    }

    /// Human-readable panel title displayed in the docked `Properties` panel and AccessKit tree.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::AssemblyPanelKind;
    /// assert_eq!(AssemblyPanelKind::Joint.title(), "Place Joint");
    /// ```
    pub const fn title(self) -> &'static str {
        ASSEMBLY_PANEL_META[self as usize].2
    }

    /// Status-bar and AccessKit prompt shown while the panel awaits viewport picks.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::AssemblyPanelKind;
    /// assert!(!AssemblyPanelKind::FreeMove.viewport_prompt().is_empty());
    /// ```
    pub const fn viewport_prompt(self) -> &'static str {
        ASSEMBLY_PANEL_META[self as usize].3
    }

    /// Build a populated [`PropertyPanelSpec`] with controls for this assembly panel.
    ///
    /// # Example
    /// ```
    /// use oblikovati_command_core::ToolLaunchMode;
    /// use oblikovati_gui::AssemblyPanelKind;
    /// let spec = AssemblyPanelKind::Simplify.default_panel_spec(ToolLaunchMode::Create);
    /// assert!(!spec.sections.is_empty());
    /// ```
    pub fn default_panel_spec(self, mode: ToolLaunchMode) -> PropertyPanelSpec {
        build_assembly_panel_spec(self, mode)
    }

    /// Build the Constraint panel spec for `constraint_type`, typing `offset` as an angle
    /// (`"0 deg"`) for `Angle` and as a length (`"0 mm"`) otherwise.
    ///
    /// # Example
    /// ```
    /// use oblikovati_command_core::ToolLaunchMode;
    /// use oblikovati_gui::AssemblyPanelKind;
    /// let spec = AssemblyPanelKind::constraint_panel_spec("Angle", ToolLaunchMode::Create);
    /// assert_eq!(spec.sections[0].controls.len(), 4);
    /// ```
    pub fn constraint_panel_spec(constraint_type: &str, mode: ToolLaunchMode) -> PropertyPanelSpec {
        let mut spec = build_assembly_panel_spec(Self::Constraint, mode);
        spec.sections = constraint_sections_for_type(constraint_type);
        spec
    }

    /// The kind of geometry that a constraint of this type connects.
    ///
    /// # Example
    /// ```
    /// use oblikovati_command_core::SelectorKind;
    /// use oblikovati_gui::AssemblyPanelKind;
    /// assert_eq!(AssemblyPanelKind::constraint_geometry("Insert"), SelectorKind::Edge);
    /// assert_eq!(AssemblyPanelKind::constraint_geometry("Mate"), SelectorKind::Face);
    /// ```
    pub fn constraint_geometry(constraint_type: &str) -> SelectorKind {
        constraint_geometry(constraint_type)
    }

    /// Return `(label, dimension, default_expression)` for the Constraint `offset` control.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::Dimension;
    /// use oblikovati_gui::AssemblyPanelKind;
    /// assert_eq!(
    ///     AssemblyPanelKind::constraint_offset_defaults("Angle"),
    ///     ("Angle", Dimension::Angle, "0 deg")
    /// );
    /// ```
    pub fn constraint_offset_defaults(
        constraint_type: &str,
    ) -> (&'static str, Dimension, &'static str) {
        constraint_offset_defaults(constraint_type)
    }
}

/// How the interaction of an assembly panel ended.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AssemblyViewportAction {
    Commit { kind: AssemblyPanelKind },
    Cancel,
}

/// The open assembly panel and the items in its selection fields. The runtime finds the items in
/// the viewport and in the Model Browser.
#[derive(Clone, Debug, Default)]
pub struct AssemblyViewportInteraction {
    active_panel: Option<AssemblyPanelKind>,
    fields: BTreeMap<String, Vec<String>>,
}

impl AssemblyViewportInteraction {
    /// Open the interaction of a panel with empty selection fields.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::{AssemblyPanelKind, AssemblyViewportInteraction};
    /// let mut vp = AssemblyViewportInteraction::default();
    /// vp.activate(AssemblyPanelKind::Constraint);
    /// assert_eq!(vp.active_panel(), Some(AssemblyPanelKind::Constraint));
    /// ```
    pub fn activate(&mut self, kind: AssemblyPanelKind) {
        self.active_panel = Some(kind);
        self.fields.clear();
    }

    /// Close the interaction and forget its items.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::{AssemblyViewportAction, AssemblyViewportInteraction};
    /// let mut vp = AssemblyViewportInteraction::default();
    /// assert_eq!(vp.cancel(), AssemblyViewportAction::Cancel);
    /// ```
    pub fn cancel(&mut self) -> AssemblyViewportAction {
        self.active_panel = None;
        self.fields.clear();
        AssemblyViewportAction::Cancel
    }

    /// Return the active declarative assembly panel kind, if one is open.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::AssemblyViewportInteraction;
    /// let vp = AssemblyViewportInteraction::default();
    /// assert_eq!(vp.active_panel(), None);
    /// ```
    pub fn active_panel(&self) -> Option<AssemblyPanelKind> {
        self.active_panel
    }

    /// Return the status-bar prompt for the active assembly panel, if one is open.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::AssemblyViewportInteraction;
    /// let vp = AssemblyViewportInteraction::default();
    /// assert_eq!(vp.active_prompt(), None);
    /// ```
    pub fn active_prompt(&self) -> Option<&'static str> {
        self.active_panel.map(AssemblyPanelKind::viewport_prompt)
    }

    /// The items of one selection field, in the order of selection.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::AssemblyViewportInteraction;
    /// let vp = AssemblyViewportInteraction::default();
    /// assert!(vp.items("components").is_empty());
    /// ```
    pub fn items(&self, field: &str) -> &[String] {
        self.fields.get(field).map_or(&[], Vec::as_slice)
    }

    /// The items of all selection fields.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::AssemblyViewportInteraction;
    /// let mut vp = AssemblyViewportInteraction::default();
    /// vp.set_items("components", vec!["occurrence/1".into()]);
    /// assert_eq!(vp.all_items().count(), 1);
    /// ```
    pub fn all_items(&self) -> impl Iterator<Item = &String> {
        self.fields.values().flatten()
    }

    /// Replace the items of one selection field.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::AssemblyViewportInteraction;
    /// let mut vp = AssemblyViewportInteraction::default();
    /// vp.set_items("components", vec!["occurrence/1".into(), "occurrence/2".into()]);
    /// assert_eq!(vp.items("components").len(), 2);
    /// ```
    pub fn set_items(&mut self, field: &str, items: Vec<String>) {
        self.fields.insert(field.to_owned(), items);
    }

    /// End a successful commit; the fields become empty, and Apply keeps the panel open.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::{AssemblyPanelKind, AssemblyViewportInteraction};
    /// let mut vp = AssemblyViewportInteraction::default();
    /// vp.activate(AssemblyPanelKind::Mirror);
    /// assert!(vp.commit(false).is_some());
    /// assert_eq!(vp.active_panel(), None);
    /// ```
    pub fn commit(&mut self, keep_open: bool) -> Option<AssemblyViewportAction> {
        let kind = self.active_panel?;
        self.fields.clear();
        if !keep_open {
            self.active_panel = None;
        }
        Some(AssemblyViewportAction::Commit { kind })
    }
}

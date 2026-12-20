// SPDX-License-Identifier: GPL-2.0-only
//! Declarative Assembly property panel catalog and viewport pick interaction hooks
//! wired from `DesktopRuntime` (#4302).

use super::assembly_panel_specs::{
    build_assembly_panel_spec, constraint_offset_defaults, constraint_sections_for_type,
};
use oblikovati_command_core::{PropertyPanelSpec, ToolLaunchMode};
use oblikovati_foundation::Dimension;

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

/// Typed viewport interaction result produced by [`AssemblyViewportInteraction`].
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum AssemblyViewportAction {
    SelectOccurrence {
        occurrence_id: u64,
    },
    PickGeometry {
        kind: AssemblyPanelKind,
        occurrence_id: u64,
        entity: String,
    },
    Commit {
        kind: AssemblyPanelKind,
        picks: Vec<(u64, String)>,
    },
    Cancel,
}

/// Stateful assembly viewport interaction hook bridging occurrence/geometry picks to
/// declarative assembly panels.
#[derive(Clone, Debug, Default)]
pub struct AssemblyViewportInteraction {
    active_panel: Option<AssemblyPanelKind>,
    picks: Vec<(u64, String)>,
    selected_occurrence: Option<u64>,
}

impl AssemblyViewportInteraction {
    /// Activate a declarative assembly panel and clear prior viewport picks.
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
        self.picks.clear();
    }

    /// Cancel the active assembly panel interaction and clear transient picks.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::{AssemblyViewportAction, AssemblyViewportInteraction};
    /// let mut vp = AssemblyViewportInteraction::default();
    /// assert_eq!(vp.cancel(), AssemblyViewportAction::Cancel);
    /// ```
    pub fn cancel(&mut self) -> AssemblyViewportAction {
        self.active_panel = None;
        self.picks.clear();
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

    /// Return the most recently selected assembly occurrence ID, if any.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::AssemblyViewportInteraction;
    /// let vp = AssemblyViewportInteraction::default();
    /// assert_eq!(vp.selected_occurrence(), None);
    /// ```
    pub fn selected_occurrence(&self) -> Option<u64> {
        self.selected_occurrence
    }

    /// Return accumulated `(occurrence_id, entity)` viewport picks for the active panel.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::AssemblyViewportInteraction;
    /// let vp = AssemblyViewportInteraction::default();
    /// assert!(vp.picks().is_empty());
    /// ```
    pub fn picks(&self) -> &[(u64, String)] {
        &self.picks
    }

    /// Record a viewport occurrence/geometry pick and emit the resulting [`AssemblyViewportAction`].
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::{AssemblyPanelKind, AssemblyViewportAction, AssemblyViewportInteraction};
    /// let mut vp = AssemblyViewportInteraction::default();
    /// vp.activate(AssemblyPanelKind::Constraint);
    /// assert_eq!(
    ///     vp.handle_occurrence_pick(1, "face:0"),
    ///     AssemblyViewportAction::PickGeometry {
    ///         kind: AssemblyPanelKind::Constraint,
    ///         occurrence_id: 1,
    ///         entity: "face:0".into(),
    ///     }
    /// );
    /// ```
    pub fn handle_occurrence_pick(
        &mut self,
        occurrence_id: u64,
        entity: &str,
    ) -> AssemblyViewportAction {
        self.selected_occurrence = Some(occurrence_id);
        let Some(kind) = self.active_panel else {
            return AssemblyViewportAction::SelectOccurrence { occurrence_id };
        };
        let label = entity.to_owned();
        self.picks.push((occurrence_id, label.clone()));
        AssemblyViewportAction::PickGeometry {
            kind,
            occurrence_id,
            entity: label,
        }
    }

    /// Commit the active assembly panel with its accumulated picks, optionally keeping it open.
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
        let picks = std::mem::take(&mut self.picks);
        if !keep_open {
            self.active_panel = None;
        }
        Some(AssemblyViewportAction::Commit { kind, picks })
    }
}

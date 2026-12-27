// SPDX-License-Identifier: GPL-2.0-only
//! Declarative Part feature and datum panel metadata and viewport interaction hooks
//! wired from `DesktopRuntime` (#4305).
//! Domain `PropertyPanelSpec` catalogs live in `oblikovati-part` per ADR-0048.

use super::part_panel_meta::PART_PANEL_META;

/// Declarative Part feature and work-feature panel kinds wired to `DesktopRuntime`.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum PartPanelKind {
    Extrude,
    Revolve,
    Sweep,
    Loft,
    Coil,
    Hole,
    Slot,
    Fillet,
    Chamfer,
    Shell,
    Draft,
    ThickenOffset,
    Mirror,
    RectangularPattern,
    CircularPattern,
    SketchDrivenPattern,
    Combine,
    Split,
    DirectEdit,
    MoveBodies,
    DeleteFace,
    ReplaceFace,
    Sculpt,
    DeleteBody,
    Rib,
    Emboss,
    Thread,
    BendPart,
    Mark,
    Finish,
    Unwrap,
    WorkPlane,
    WorkAxis,
    WorkPoint,
    Ucs,
    IMate,
    Simplify,
    RepairBodies,
    CopyObject,
    Derive,
    IPart,
    ExportObjects,
    ShapeGenerator,
    Decal,
    AlignForm,
}

const _: () = assert!(PART_PANEL_META.len() == PartPanelKind::ALL.len());

impl PartPanelKind {
    /// Complete ordered list of every declarative Part feature and datum panel kind.
    pub const ALL: &'static [Self] = &[
        Self::Extrude,
        Self::Revolve,
        Self::Sweep,
        Self::Loft,
        Self::Coil,
        Self::Hole,
        Self::Slot,
        Self::Fillet,
        Self::Chamfer,
        Self::Shell,
        Self::Draft,
        Self::ThickenOffset,
        Self::Mirror,
        Self::RectangularPattern,
        Self::CircularPattern,
        Self::SketchDrivenPattern,
        Self::Combine,
        Self::Split,
        Self::DirectEdit,
        Self::MoveBodies,
        Self::DeleteFace,
        Self::ReplaceFace,
        Self::Sculpt,
        Self::DeleteBody,
        Self::Rib,
        Self::Emboss,
        Self::Thread,
        Self::BendPart,
        Self::Mark,
        Self::Finish,
        Self::Unwrap,
        Self::WorkPlane,
        Self::WorkAxis,
        Self::WorkPoint,
        Self::Ucs,
        Self::IMate,
        Self::Simplify,
        Self::RepairBodies,
        Self::CopyObject,
        Self::Derive,
        Self::IPart,
        Self::ExportObjects,
        Self::ShapeGenerator,
        Self::Decal,
        Self::AlignForm,
    ];

    /// Canonical `Part.*` command ID for this Part panel.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::PartPanelKind;
    /// assert_eq!(PartPanelKind::Extrude.command_id(), "Part.Extrude");
    /// ```
    pub const fn command_id(self) -> &'static str {
        PART_PANEL_META[self as usize].command_id
    }

    /// Underlying `oblikovati-part` `FeatureSlice` command ID.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::PartPanelKind;
    /// assert_eq!(PartPanelKind::Extrude.slice_command_id(), "Create.Extrude");
    /// ```
    pub const fn slice_command_id(self) -> &'static str {
        PART_PANEL_META[self as usize].slice_command_id
    }

    /// Resolve a `Part.*` or registered `FeatureSlice` command ID into its [`PartPanelKind`].
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::PartPanelKind;
    /// assert_eq!(PartPanelKind::from_command_id("Part.Extrude"), Some(PartPanelKind::Extrude));
    /// assert_eq!(PartPanelKind::from_command_id("Create.Extrude"), Some(PartPanelKind::Extrude));
    /// ```
    pub fn from_command_id(id: &str) -> Option<Self> {
        PART_PANEL_META
            .iter()
            .find(|m| m.command_id == id || m.slice_command_id == id)
            .map(|m| m.kind)
    }

    /// Human-readable panel title displayed in the docked `Properties` panel and AccessKit tree.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::PartPanelKind;
    /// assert_eq!(PartPanelKind::WorkPlane.title(), "Work Plane");
    /// ```
    pub const fn title(self) -> &'static str {
        PART_PANEL_META[self as usize].title
    }

    /// Status-bar and AccessKit prompt shown while the panel awaits viewport picks.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::PartPanelKind;
    /// assert!(!PartPanelKind::Fillet.viewport_prompt().is_empty());
    /// ```
    pub const fn viewport_prompt(self) -> &'static str {
        PART_PANEL_META[self as usize].viewport_prompt
    }
}

pub use super::part_panel_interaction::PartPanelInteraction;

// SPDX-License-Identifier: GPL-2.0-only
//! Declarative Part feature and datum panel metadata and viewport interaction hooks
//! wired from `DesktopRuntime` (#4305).
//! Domain `PropertyPanelSpec` catalogs live in `oblikovati-part` per ADR-0048.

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
}

struct PartPanelMeta {
    kind: PartPanelKind,
    command_id: &'static str,
    slice_command_id: &'static str,
    title: &'static str,
    viewport_prompt: &'static str,
}

const fn meta(
    kind: PartPanelKind,
    command_id: &'static str,
    slice_command_id: &'static str,
    title: &'static str,
    viewport_prompt: &'static str,
) -> PartPanelMeta {
    PartPanelMeta {
        kind,
        command_id,
        slice_command_id,
        title,
        viewport_prompt,
    }
}

const PART_PANEL_META: &[PartPanelMeta] = &[
    meta(
        PartPanelKind::Extrude,
        "Part.Extrude",
        "Create.Extrude",
        "Extrude",
        "Select closed sketch profile to extrude",
    ),
    meta(
        PartPanelKind::Revolve,
        "Part.Revolve",
        "Create.Revolve",
        "Revolve",
        "Select profile and axis to revolve",
    ),
    meta(
        PartPanelKind::Sweep,
        "Part.Sweep",
        "Create.Sweep",
        "Sweep",
        "Select profile and sweep path",
    ),
    meta(
        PartPanelKind::Loft,
        "Part.Loft",
        "Create.Loft",
        "Loft",
        "Select two or more loft sections",
    ),
    meta(
        PartPanelKind::Coil,
        "Part.Coil",
        "Create.Coil",
        "Coil",
        "Select closed profile and coil axis",
    ),
    meta(
        PartPanelKind::Hole,
        "Part.Hole",
        "Modify.Hole",
        "Hole",
        "Select sketch centers or face for hole placement",
    ),
    meta(
        PartPanelKind::Slot,
        "Part.Slot",
        "Modify.Slot",
        "Slot",
        "Select placement face or sketch points for slot",
    ),
    meta(
        PartPanelKind::Fillet,
        "Part.Fillet",
        "Modify.Fillet",
        "Fillet",
        "Select edges or loops to fillet",
    ),
    meta(
        PartPanelKind::Chamfer,
        "Part.Chamfer",
        "Modify.Chamfer",
        "Chamfer",
        "Select edges to chamfer",
    ),
    meta(
        PartPanelKind::Shell,
        "Part.Shell",
        "Modify.Shell",
        "Shell",
        "Select faces to remove for hollow shell",
    ),
    meta(
        PartPanelKind::Draft,
        "Part.Draft",
        "Modify.Draft",
        "Face Draft",
        "Select pull direction and faces to draft",
    ),
    meta(
        PartPanelKind::ThickenOffset,
        "Part.ThickenOffset",
        "Modify.ThickenOffset",
        "Thicken/Offset",
        "Select faces or quilt to thicken or offset",
    ),
    meta(
        PartPanelKind::Mirror,
        "Part.Mirror",
        "Pattern.Mirror",
        "Mirror",
        "Select features or solid and mirror plane",
    ),
    meta(
        PartPanelKind::RectangularPattern,
        "Part.RectangularPattern",
        "Pattern.Rectangular",
        "Rectangular Pattern",
        "Select features and direction references",
    ),
    meta(
        PartPanelKind::CircularPattern,
        "Part.CircularPattern",
        "Pattern.Circular",
        "Circular Pattern",
        "Select features and rotation axis",
    ),
    meta(
        PartPanelKind::SketchDrivenPattern,
        "Part.SketchDrivenPattern",
        "Pattern.SketchDriven",
        "Sketch Driven Pattern",
        "Select features and sketch point set",
    ),
    meta(
        PartPanelKind::Combine,
        "Part.Combine",
        "Modify.Combine",
        "Combine",
        "Select base solid and toolbodies to combine",
    ),
    meta(
        PartPanelKind::Split,
        "Part.Split",
        "Modify.Split",
        "Split",
        "Select split tool and target faces or solid",
    ),
    meta(
        PartPanelKind::DirectEdit,
        "Part.DirectEdit",
        "Modify.DirectEdit",
        "Direct Edit",
        "Select faces or solids for direct manipulation",
    ),
    meta(
        PartPanelKind::MoveBodies,
        "Part.MoveBodies",
        "Modify.MoveBodies",
        "Move Bodies",
        "Select solid or surface bodies to transform",
    ),
    meta(
        PartPanelKind::DeleteFace,
        "Part.DeleteFace",
        "Modify.DeleteFace",
        "Delete Face",
        "Select faces to delete from body",
    ),
    meta(
        PartPanelKind::ReplaceFace,
        "Part.ReplaceFace",
        "Modify.ReplaceFace",
        "Replace Face",
        "Select existing faces and replacement surface",
    ),
    meta(
        PartPanelKind::Sculpt,
        "Part.Sculpt",
        "Modify.Sculpt",
        "Sculpt",
        "Select bounding surfaces to fill or remove",
    ),
    meta(
        PartPanelKind::DeleteBody,
        "Part.DeleteBody",
        "Modify.DeleteBody",
        "Delete Body",
        "Select solid or surface body to delete",
    ),
    meta(
        PartPanelKind::Rib,
        "Part.Rib",
        "Create.Rib",
        "Rib",
        "Select open sketch line for rib",
    ),
    meta(
        PartPanelKind::Emboss,
        "Part.Emboss",
        "Create.Emboss",
        "Emboss",
        "Select sketch profile to emboss",
    ),
    meta(
        PartPanelKind::Thread,
        "Part.Thread",
        "Modify.Thread",
        "Thread",
        "Select cylindrical or conical face to thread",
    ),
    meta(
        PartPanelKind::BendPart,
        "Part.BendPart",
        "Modify.BendPart",
        "Bend Part",
        "Select sketch bend line on solid body",
    ),
    meta(
        PartPanelKind::Mark,
        "Part.Mark",
        "Modify.Mark",
        "Mark",
        "Select sketch geometry to imprint on body",
    ),
    meta(
        PartPanelKind::Finish,
        "Part.Finish",
        "Modify.Finish",
        "Finish",
        "Select faces or bodies for surface finish",
    ),
    meta(
        PartPanelKind::Unwrap,
        "Part.Unwrap",
        "Create.Unwrap",
        "Unwrap",
        "Select planar or cylindrical face to unwrap",
    ),
    meta(
        PartPanelKind::WorkPlane,
        "Part.WorkPlane",
        "WorkPlane.Offset",
        "Work Plane",
        "Select reference plane, face, edge, or points",
    ),
    meta(
        PartPanelKind::WorkAxis,
        "Part.WorkAxis",
        "WorkAxis.Line",
        "Work Axis",
        "Select linear edge, revolved face, or two points",
    ),
    meta(
        PartPanelKind::WorkPoint,
        "Part.WorkPoint",
        "WorkPoint.Coordinates",
        "Work Point",
        "Select vertex, loop center, or intersection",
    ),
    meta(
        PartPanelKind::Ucs,
        "Part.Ucs",
        "Work.UCS",
        "UCS",
        "Select origin point, X direction, and Y direction",
    ),
    meta(
        PartPanelKind::IMate,
        "Part.CreateIMate",
        "Manage.IMate",
        "Create iMate",
        "Select a face for the iMate",
    ),
    meta(
        PartPanelKind::Simplify,
        "Part.Simplify",
        "Part.Simplify",
        "Simplify",
        "Select bodies to remove, or an envelope",
    ),
    meta(
        PartPanelKind::RepairBodies,
        "Part.RepairBodies",
        "Part.RepairBodies",
        "Repair Bodies",
        "Select a body to repair",
    ),
    meta(
        PartPanelKind::CopyObject,
        "Part.CopyObject",
        "Modify.CopyObject",
        "Copy Object",
        "Select bodies to copy",
    ),
    meta(
        PartPanelKind::Derive,
        "Part.Derive",
        "Create.Derive",
        "Derive",
        "Enter the path of the Part to derive from",
    ),
    meta(
        PartPanelKind::IPart,
        "Part.CreateIPart",
        "Manage.CreateIPart",
        "iPart Author",
        "Choose the columns of the table and enter the values of each member",
    ),
    meta(
        PartPanelKind::ExportObjects,
        "Part.ExportObjects",
        "Manage.ExportObjects",
        "Export Objects",
        "Select the objects that a derived part gets from this part",
    ),
    meta(
        PartPanelKind::ShapeGenerator,
        "Part.ShapeGenerator",
        "Manage.ShapeGenerator",
        "Shape Generator",
        "Configure Shape Generator study settings for the part",
    ),
];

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

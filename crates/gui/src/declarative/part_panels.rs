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
    Decal,
    Thread,
    BendPart,
    Mark,
    Finish,
    Unwrap,
    WorkPlane,
    WorkAxis,
    WorkPoint,
    Ucs,
}

struct PartPanelMeta {
    kind: PartPanelKind,
    command_id: &'static str,
    slice_command_id: Option<&'static str>,
    title: &'static str,
    viewport_prompt: &'static str,
}

const PART_PANEL_META: &[PartPanelMeta] = &[
    PartPanelMeta {
        kind: PartPanelKind::Extrude,
        command_id: "Part.Extrude",
        slice_command_id: Some("Create.Extrude"),
        title: "Extrude",
        viewport_prompt: "Select closed sketch profile to extrude",
    },
    PartPanelMeta {
        kind: PartPanelKind::Revolve,
        command_id: "Part.Revolve",
        slice_command_id: Some("Create.Revolve"),
        title: "Revolve",
        viewport_prompt: "Select profile and axis to revolve",
    },
    PartPanelMeta {
        kind: PartPanelKind::Sweep,
        command_id: "Part.Sweep",
        slice_command_id: Some("Create.Sweep"),
        title: "Sweep",
        viewport_prompt: "Select profile and sweep path",
    },
    PartPanelMeta {
        kind: PartPanelKind::Loft,
        command_id: "Part.Loft",
        slice_command_id: Some("Create.Loft"),
        title: "Loft",
        viewport_prompt: "Select two or more loft sections",
    },
    PartPanelMeta {
        kind: PartPanelKind::Coil,
        command_id: "Part.Coil",
        slice_command_id: None,
        title: "Coil",
        viewport_prompt: "Select closed profile and coil axis",
    },
    PartPanelMeta {
        kind: PartPanelKind::Hole,
        command_id: "Part.Hole",
        slice_command_id: Some("Modify.Hole"),
        title: "Hole",
        viewport_prompt: "Select sketch centers or face for hole placement",
    },
    PartPanelMeta {
        kind: PartPanelKind::Slot,
        command_id: "Part.Slot",
        slice_command_id: None,
        title: "Slot",
        viewport_prompt: "Select placement face or sketch points for slot",
    },
    PartPanelMeta {
        kind: PartPanelKind::Fillet,
        command_id: "Part.Fillet",
        slice_command_id: Some("Modify.Fillet"),
        title: "Fillet",
        viewport_prompt: "Select edges or loops to fillet",
    },
    PartPanelMeta {
        kind: PartPanelKind::Chamfer,
        command_id: "Part.Chamfer",
        slice_command_id: Some("Modify.Chamfer"),
        title: "Chamfer",
        viewport_prompt: "Select edges to chamfer",
    },
    PartPanelMeta {
        kind: PartPanelKind::Shell,
        command_id: "Part.Shell",
        slice_command_id: Some("Modify.Shell"),
        title: "Shell",
        viewport_prompt: "Select faces to remove for hollow shell",
    },
    PartPanelMeta {
        kind: PartPanelKind::Draft,
        command_id: "Part.Draft",
        slice_command_id: Some("Modify.Draft"),
        title: "Face Draft",
        viewport_prompt: "Select pull direction and faces to draft",
    },
    PartPanelMeta {
        kind: PartPanelKind::ThickenOffset,
        command_id: "Part.ThickenOffset",
        slice_command_id: Some("Modify.ThickenOffset"),
        title: "Thicken/Offset",
        viewport_prompt: "Select faces or quilt to thicken or offset",
    },
    PartPanelMeta {
        kind: PartPanelKind::Mirror,
        command_id: "Part.Mirror",
        slice_command_id: Some("Pattern.Mirror"),
        title: "Mirror",
        viewport_prompt: "Select features or solid and mirror plane",
    },
    PartPanelMeta {
        kind: PartPanelKind::RectangularPattern,
        command_id: "Part.RectangularPattern",
        slice_command_id: Some("Pattern.Rectangular"),
        title: "Rectangular Pattern",
        viewport_prompt: "Select features and direction references",
    },
    PartPanelMeta {
        kind: PartPanelKind::CircularPattern,
        command_id: "Part.CircularPattern",
        slice_command_id: Some("Pattern.Circular"),
        title: "Circular Pattern",
        viewport_prompt: "Select features and rotation axis",
    },
    PartPanelMeta {
        kind: PartPanelKind::SketchDrivenPattern,
        command_id: "Part.SketchDrivenPattern",
        slice_command_id: None,
        title: "Sketch Driven Pattern",
        viewport_prompt: "Select features and sketch point set",
    },
    PartPanelMeta {
        kind: PartPanelKind::Combine,
        command_id: "Part.Combine",
        slice_command_id: Some("Modify.Combine"),
        title: "Combine",
        viewport_prompt: "Select base solid and toolbodies to combine",
    },
    PartPanelMeta {
        kind: PartPanelKind::Split,
        command_id: "Part.Split",
        slice_command_id: Some("Modify.Split"),
        title: "Split",
        viewport_prompt: "Select split tool and target faces or solid",
    },
    PartPanelMeta {
        kind: PartPanelKind::DirectEdit,
        command_id: "Part.DirectEdit",
        slice_command_id: Some("Modify.DirectEdit"),
        title: "Direct Edit",
        viewport_prompt: "Select faces or solids for direct manipulation",
    },
    PartPanelMeta {
        kind: PartPanelKind::MoveBodies,
        command_id: "Part.MoveBodies",
        slice_command_id: Some("Modify.MoveBodies"),
        title: "Move Bodies",
        viewport_prompt: "Select solid or surface bodies to transform",
    },
    PartPanelMeta {
        kind: PartPanelKind::DeleteFace,
        command_id: "Part.DeleteFace",
        slice_command_id: Some("Modify.DeleteFace"),
        title: "Delete Face",
        viewport_prompt: "Select faces to delete from body",
    },
    PartPanelMeta {
        kind: PartPanelKind::ReplaceFace,
        command_id: "Part.ReplaceFace",
        slice_command_id: Some("Modify.ReplaceFace"),
        title: "Replace Face",
        viewport_prompt: "Select existing faces and replacement surface",
    },
    PartPanelMeta {
        kind: PartPanelKind::Sculpt,
        command_id: "Part.Sculpt",
        slice_command_id: Some("Modify.Sculpt"),
        title: "Sculpt",
        viewport_prompt: "Select bounding surfaces to fill or remove",
    },
    PartPanelMeta {
        kind: PartPanelKind::DeleteBody,
        command_id: "Part.DeleteBody",
        slice_command_id: Some("Modify.DeleteBody"),
        title: "Delete Body",
        viewport_prompt: "Select solid or surface body to delete",
    },
    PartPanelMeta {
        kind: PartPanelKind::Rib,
        command_id: "Part.Rib",
        slice_command_id: None,
        title: "Rib",
        viewport_prompt: "Select open sketch profile for rib web",
    },
    PartPanelMeta {
        kind: PartPanelKind::Emboss,
        command_id: "Part.Emboss",
        slice_command_id: None,
        title: "Emboss",
        viewport_prompt: "Select sketch profile or text to emboss",
    },
    PartPanelMeta {
        kind: PartPanelKind::Decal,
        command_id: "Part.Decal",
        slice_command_id: None,
        title: "Decal",
        viewport_prompt: "Select sketch image and target face",
    },
    PartPanelMeta {
        kind: PartPanelKind::Thread,
        command_id: "Part.Thread",
        slice_command_id: None,
        title: "Thread",
        viewport_prompt: "Select cylindrical or conical face to thread",
    },
    PartPanelMeta {
        kind: PartPanelKind::BendPart,
        command_id: "Part.BendPart",
        slice_command_id: None,
        title: "Bend Part",
        viewport_prompt: "Select sketch bend line on solid body",
    },
    PartPanelMeta {
        kind: PartPanelKind::Mark,
        command_id: "Part.Mark",
        slice_command_id: None,
        title: "Mark",
        viewport_prompt: "Select sketch geometry to imprint on body",
    },
    PartPanelMeta {
        kind: PartPanelKind::Finish,
        command_id: "Part.Finish",
        slice_command_id: None,
        title: "Finish",
        viewport_prompt: "Select faces or bodies for surface finish",
    },
    PartPanelMeta {
        kind: PartPanelKind::Unwrap,
        command_id: "Part.Unwrap",
        slice_command_id: None,
        title: "Unwrap",
        viewport_prompt: "Select faces to unwrap onto a planar surface",
    },
    PartPanelMeta {
        kind: PartPanelKind::WorkPlane,
        command_id: "Part.WorkPlane",
        slice_command_id: Some("WorkPlane.Offset"),
        title: "Work Plane",
        viewport_prompt: "Select reference plane, face, edge, or points",
    },
    PartPanelMeta {
        kind: PartPanelKind::WorkAxis,
        command_id: "Part.WorkAxis",
        slice_command_id: Some("WorkAxis.Line"),
        title: "Work Axis",
        viewport_prompt: "Select linear edge, revolved face, or two points",
    },
    PartPanelMeta {
        kind: PartPanelKind::WorkPoint,
        command_id: "Part.WorkPoint",
        slice_command_id: Some("WorkPoint.Coordinates"),
        title: "Work Point",
        viewport_prompt: "Select vertex, loop center, or intersection",
    },
    PartPanelMeta {
        kind: PartPanelKind::Ucs,
        command_id: "Part.Ucs",
        slice_command_id: None,
        title: "UCS",
        viewport_prompt: "Select origin point, X direction, and Y direction",
    },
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
        Self::Decal,
        Self::Thread,
        Self::BendPart,
        Self::Mark,
        Self::Finish,
        Self::Unwrap,
        Self::WorkPlane,
        Self::WorkAxis,
        Self::WorkPoint,
        Self::Ucs,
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

    /// Underlying `oblikovati-part` `FeatureSlice` command ID when a vertical slice exists.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::PartPanelKind;
    /// assert_eq!(PartPanelKind::Extrude.slice_command_id(), Some("Create.Extrude"));
    /// ```
    pub const fn slice_command_id(self) -> Option<&'static str> {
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
            .find(|m| m.command_id == id || m.slice_command_id == Some(id))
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

    /// Build a declarative [`oblikovati_command_core::PropertyPanelSpec`] with real controls
    /// for panels that do not yet delegate to an `oblikovati-part` vertical slice.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::PartPanelKind;
    /// let spec = PartPanelKind::Thread.declarative_panel_spec("Thread".into());
    /// assert!(!spec.sections.is_empty());
    /// ```
    pub fn declarative_panel_spec(
        self,
        title: String,
    ) -> oblikovati_command_core::PropertyPanelSpec {
        super::part_panel_specs::build_declarative_part_panel_spec(self, title)
    }
}

/// Stateful viewport interaction tracker for the active declarative Part feature panel.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PartPanelInteraction {
    active_panel: Option<PartPanelKind>,
    picked_refs: Vec<String>,
    preview_dirty: bool,
}

impl PartPanelInteraction {
    /// Activate `kind` as the current live Part feature panel and reset pick/preview state.
    pub fn activate(&mut self, kind: PartPanelKind) {
        self.active_panel = Some(kind);
        self.picked_refs.clear();
        self.preview_dirty = false;
    }

    /// Clear the active Part feature panel, picks, and preview state, returning the dismissed kind.
    pub fn cancel(&mut self) -> Option<PartPanelKind> {
        self.picked_refs.clear();
        self.preview_dirty = false;
        self.active_panel.take()
    }

    /// Return the currently armed Part feature panel kind, if any.
    pub const fn active_panel(&self) -> Option<PartPanelKind> {
        self.active_panel
    }

    /// Return the viewport prompt for the active Part feature panel, if any.
    pub fn active_prompt(&self) -> Option<&'static str> {
        self.active_panel.map(PartPanelKind::viewport_prompt)
    }

    /// Record a viewport entity pick for the active panel and flag preview regeneration.
    pub fn record_pick(&mut self, entity_ref: impl Into<String>) -> bool {
        if self.active_panel.is_none() {
            return false;
        }
        let key = entity_ref.into();
        if self.picked_refs.contains(&key) {
            return false;
        }
        self.picked_refs.push(key);
        self.preview_dirty = true;
        true
    }

    /// Clear recorded viewport picks and flag preview regeneration.
    pub fn clear_picks(&mut self) {
        self.picked_refs.clear();
        self.preview_dirty = true;
    }

    /// Return the entity references picked in the viewport for the active panel.
    pub fn picked_refs(&self) -> &[String] {
        &self.picked_refs
    }

    /// Return `true` when viewport picks changed and preview geometry should be rebuilt.
    pub const fn preview_dirty(&self) -> bool {
        self.preview_dirty
    }

    /// Acknowledge that the live viewport preview has been regenerated.
    pub fn clear_preview_dirty(&mut self) {
        self.preview_dirty = false;
    }
}

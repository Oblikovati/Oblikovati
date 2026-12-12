// SPDX-License-Identifier: GPL-2.0-only
//! Declarative `oblikovati-command-core` `PropertyPanelSpec` definitions for Wave 2
//! Assembly tools (constraints, joints, BOM, patterns, mirror, copy, in-place edit,
//! simplify, express mode, and occurrence properties; #4302).

use super::property_panel::blueprint::{
    SectionBlueprint, chc, materialize_sections, qty, sec, sel, tog,
};
use oblikovati_command_core::{PanelSection, PropertyPanelSpec, SelectorKind, ToolLaunchMode};
use oblikovati_foundation::Dimension;

/// Exhaustive catalog of Wave 2 declarative Assembly panels rendered by [`super::GenericPropertyPanel`].
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum AssemblyPanelKind {
    PlaceComponent,
    FreeMove,
    FreeRotate,
    Constraint,
    ConstraintSet,
    Joint,
    ComponentPattern,
    ComponentMirror,
    ComponentCopy,
    BillOfMaterials,
    Simplify,
    InPlaceEdit,
    ExpressMode,
    Finish,
    OccurrenceProperties,
}

const ASSEMBLY_META: &[(AssemblyPanelKind, &str, &str, &str)] = &[
    (
        AssemblyPanelKind::PlaceComponent,
        "Assembly.PlaceComponent",
        "Place Component",
        "Select a part or subassembly file and pick placement position",
    ),
    (
        AssemblyPanelKind::FreeMove,
        "Assembly.FreeMove",
        "Free Move",
        "Select a component occurrence and drag to translate in 3D space",
    ),
    (
        AssemblyPanelKind::FreeRotate,
        "Assembly.FreeRotate",
        "Free Rotate",
        "Select a component occurrence and drag to rotate about its center",
    ),
    (
        AssemblyPanelKind::Constraint,
        "Assembly.Constraint",
        "Place Constraint",
        "Select two mating geometries and choose Mate, Flush, Angle, Tangent, or Insert",
    ),
    (
        AssemblyPanelKind::ConstraintSet,
        "Assembly.ConstraintSet",
        "Constraint Set",
        "Select two coordinate systems to lock all six degrees of freedom",
    ),
    (
        AssemblyPanelKind::Joint,
        "Assembly.Joint",
        "Place Joint",
        "Select two joint origins and configure joint type, gap, and limits",
    ),
    (
        AssemblyPanelKind::ComponentPattern,
        "Assembly.ComponentPattern",
        "Pattern Components",
        "Select seed components and specify Associative, Rectangular, or Circular layout",
    ),
    (
        AssemblyPanelKind::ComponentMirror,
        "Assembly.ComponentMirror",
        "Mirror Components",
        "Select components and mirror plane to create mirrored or reused instances",
    ),
    (
        AssemblyPanelKind::ComponentCopy,
        "Assembly.ComponentCopy",
        "Copy Components",
        "Select components and choose copy, reuse, or exclude disposition",
    ),
    (
        AssemblyPanelKind::BillOfMaterials,
        "Assembly.BillOfMaterials",
        "Bill of Materials",
        "Inspect Structured, Parts Only, or Model Data BOM and export CSV",
    ),
    (
        AssemblyPanelKind::Simplify,
        "Assembly.Simplify",
        "Simplify Assembly",
        "Exclude components, fill voids, remove features, and output a simplified part",
    ),
    (
        AssemblyPanelKind::InPlaceEdit,
        "Assembly.InPlaceEdit",
        "Create In-Place Component",
        "Specify new component filename, template, BOM structure, and placement plane",
    ),
    (
        AssemblyPanelKind::ExpressMode,
        "Assembly.ExpressMode",
        "Express Mode",
        "Configure lightweight cached display threshold and Load Full toggle",
    ),
    (
        AssemblyPanelKind::Finish,
        "Assembly.Finish",
        "Assembly Finish",
        "Select component faces and apply appearance, coating, or surface finish",
    ),
    (
        AssemblyPanelKind::OccurrenceProperties,
        "Assembly.OccurrenceProperties",
        "Occurrence Properties",
        "Inspect and edit grounding, visibility, enabled, adaptive, flexible, and BOM structure",
    ),
];

const _: () = assert!(ASSEMBLY_META.len() == AssemblyPanelKind::ALL.len());

impl AssemblyPanelKind {
    /// Complete ordered list of every declarative Assembly panel kind.
    pub const ALL: &'static [Self] = &[
        Self::PlaceComponent,
        Self::FreeMove,
        Self::FreeRotate,
        Self::Constraint,
        Self::ConstraintSet,
        Self::Joint,
        Self::ComponentPattern,
        Self::ComponentMirror,
        Self::ComponentCopy,
        Self::BillOfMaterials,
        Self::Simplify,
        Self::InPlaceEdit,
        Self::ExpressMode,
        Self::Finish,
        Self::OccurrenceProperties,
    ];

    const fn meta(self) -> (&'static str, &'static str, &'static str) {
        let (_, id, title, prompt) = ASSEMBLY_META[self as usize];
        (id, title, prompt)
    }

    /// Canonical command ID for this assembly panel.
    ///
    /// # Example
    /// ```ignore
    /// assert_eq!(AssemblyPanelKind::Joint.command_id(), "Assembly.Joint");
    /// ```
    pub const fn command_id(self) -> &'static str {
        self.meta().0
    }

    /// Resolve a canonical command ID back into its [`AssemblyPanelKind`].
    ///
    /// # Example
    /// ```ignore
    /// assert_eq!(AssemblyPanelKind::from_command_id("Assembly.Joint"), Some(AssemblyPanelKind::Joint));
    /// ```
    pub fn from_command_id(id: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|k| k.command_id() == id)
    }

    /// Human-readable panel title displayed in the docked `Properties` panel and AccessKit tree.
    ///
    /// # Example
    /// ```ignore
    /// assert_eq!(AssemblyPanelKind::Joint.title(), "Place Joint");
    /// ```
    pub const fn title(self) -> &'static str {
        self.meta().1
    }

    /// Status-bar and AccessKit prompt shown while the panel awaits viewport picks.
    ///
    /// # Example
    /// ```ignore
    /// assert!(!AssemblyPanelKind::Joint.prompt().is_empty());
    /// ```
    pub const fn prompt(self) -> &'static str {
        self.meta().2
    }

    /// Build the canonical [`PropertyPanelSpec`] rendered by [`super::GenericPropertyPanel`].
    ///
    /// # Example
    /// ```ignore
    /// let spec = AssemblyPanelKind::Constraint.panel_spec(ToolLaunchMode::Create);
    /// assert_eq!(spec.command_id, "Assembly.Constraint");
    /// ```
    pub fn panel_spec(self, mode: ToolLaunchMode) -> PropertyPanelSpec {
        let title = super::property_panel::panel_title(&mode, self.title());
        let mut spec = PropertyPanelSpec::new(self.command_id(), title);
        spec.sections = build_sections(self);
        spec
    }
}

const ASSEMBLY_SECTIONS: &[(AssemblyPanelKind, &[SectionBlueprint])] = &[
    (
        AssemblyPanelKind::PlaceComponent,
        &[sec(
            "place_comp",
            "Component Placement",
            &[
                tog("ground_first", "Ground at Origin", true),
                tog("place_grounded", "Place Grounded", false),
            ],
        )],
    ),
    (
        AssemblyPanelKind::FreeMove,
        &[sec(
            "free_move",
            "Free Move",
            &[
                sel("occ", "Component", SelectorKind::Body, 1, Some(1)),
                qty("dx", "Delta X", Dimension::Length, "0 mm"),
                qty("dy", "Delta Y", Dimension::Length, "0 mm"),
                qty("dz", "Delta Z", Dimension::Length, "0 mm"),
            ],
        )],
    ),
    (
        AssemblyPanelKind::FreeRotate,
        &[sec(
            "free_rotate",
            "Free Rotate",
            &[
                sel("occ", "Component", SelectorKind::Body, 1, Some(1)),
                qty("angle", "Angle", Dimension::Angle, "90 deg"),
            ],
        )],
    ),
    (
        AssemblyPanelKind::Constraint,
        &[sec(
            "constraint",
            "Assembly Constraint",
            &[
                chc(
                    "type",
                    "Constraint Type",
                    &["Mate", "Flush", "Angle", "Tangent", "Insert", "Symmetry"],
                    "Mate",
                ),
                sel("first", "Selection 1", SelectorKind::Face, 1, Some(1)),
                sel("second", "Selection 2", SelectorKind::Face, 1, Some(1)),
                qty("offset", "Offset / Angle", Dimension::Length, "0 mm"),
                tog("predict_offset", "Predict Offset and Orientation", false),
            ],
        )],
    ),
    (
        AssemblyPanelKind::ConstraintSet,
        &[sec(
            "constraint_set",
            "UCS Constraint Set",
            &[
                sel("ucs_a", "First UCS", SelectorKind::WorkPlane, 1, Some(1)),
                sel("ucs_b", "Second UCS", SelectorKind::WorkPlane, 1, Some(1)),
                tog("show_preview", "Show Preview", true),
            ],
        )],
    ),
    (
        AssemblyPanelKind::Joint,
        &[sec(
            "joint",
            "Assembly Joint",
            &[
                chc(
                    "joint_type",
                    "Type",
                    &[
                        "Automatic",
                        "Rigid",
                        "Rotational",
                        "Slider",
                        "Cylindrical",
                        "Planar",
                        "Ball",
                    ],
                    "Automatic",
                ),
                sel("origin_a", "Origin 1", SelectorKind::Face, 1, Some(1)),
                sel("origin_b", "Origin 2", SelectorKind::Face, 1, Some(1)),
                qty("gap", "Gap", Dimension::Length, "0 mm"),
                tog("flip", "Invert Alignment", false),
            ],
        )],
    ),
    (
        AssemblyPanelKind::ComponentPattern,
        &[sec(
            "comp_pattern",
            "Pattern Components",
            &[
                chc(
                    "mode",
                    "Pattern Mode",
                    &["Associative", "Rectangular", "Circular"],
                    "Rectangular",
                ),
                sel("seeds", "Components", SelectorKind::Body, 1, None),
                qty("count", "Column Count", Dimension::Unitless, "2"),
                qty("spacing", "Column Spacing", Dimension::Length, "20 mm"),
            ],
        )],
    ),
    (
        AssemblyPanelKind::ComponentMirror,
        &[sec(
            "comp_mirror",
            "Mirror Components",
            &[
                sel("components", "Components", SelectorKind::Body, 1, None),
                sel("plane", "Mirror Plane", SelectorKind::WorkPlane, 1, Some(1)),
                tog("reuse_standard", "Reuse Standard Content", true),
            ],
        )],
    ),
    (
        AssemblyPanelKind::ComponentCopy,
        &[sec(
            "comp_copy",
            "Copy Components",
            &[
                sel("components", "Components", SelectorKind::Body, 1, None),
                chc(
                    "action",
                    "Default Action",
                    &["Copy", "Reuse", "Exclude"],
                    "Copy",
                ),
                tog("preserve_constraints", "Preserve Relationships", true),
            ],
        )],
    ),
    (
        AssemblyPanelKind::BillOfMaterials,
        &[sec(
            "bom",
            "Bill of Materials",
            &[
                chc(
                    "view",
                    "BOM View",
                    &["Model Data", "Structured", "Parts Only"],
                    "Structured",
                ),
                tog("merge_pn", "Enable Row Merge on Part Number", true),
            ],
        )],
    ),
    (
        AssemblyPanelKind::Simplify,
        &[sec(
            "simplify",
            "Simplify Assembly",
            &[
                chc(
                    "output",
                    "Output Style",
                    &[
                        "Single Solid Body Merging Out Seams",
                        "Single Solid Body Maintaining Seams",
                        "Maintain Each Solid as Solid Body",
                        "Single Composite Feature",
                    ],
                    "Single Solid Body Merging Out Seams",
                ),
                tog("remove_holes", "Remove Holes", false),
                tog("remove_fillets", "Remove Fillets", false),
                tog("fill_voids", "Fill Internal Voids", true),
            ],
        )],
    ),
    (
        AssemblyPanelKind::InPlaceEdit,
        &[sec(
            "in_place",
            "Create In-Place Component",
            &[
                chc(
                    "bom_struct",
                    "Default BOM Structure",
                    &["Normal", "Phantom", "Reference", "Purchased", "Inseparable"],
                    "Normal",
                ),
                tog(
                    "constrain_sketch",
                    "Constrain Sketch Plane to Selected Face",
                    true,
                ),
            ],
        )],
    ),
    (
        AssemblyPanelKind::ExpressMode,
        &[sec(
            "express",
            "Express Mode",
            &[
                tog("enable_express", "Enable Express Mode", true),
                qty(
                    "threshold",
                    "Unique File Threshold",
                    Dimension::Unitless,
                    "500",
                ),
            ],
        )],
    ),
    (
        AssemblyPanelKind::Finish,
        &[sec(
            "finish",
            "Assembly Finish",
            &[
                sel("faces", "Included Faces", SelectorKind::Face, 1, None),
                chc(
                    "finish_type",
                    "Finish Type",
                    &["Appearance", "Material Coating", "Surface Texture", "Paint"],
                    "Appearance",
                ),
            ],
        )],
    ),
    (
        AssemblyPanelKind::OccurrenceProperties,
        &[sec(
            "occ_props",
            "Occurrence State",
            &[
                tog("grounded", "Grounded", false),
                tog("visible", "Visible", true),
                tog("enabled", "Enabled", true),
                tog("flexible", "Flexible", false),
                chc(
                    "bom_structure",
                    "BOM Structure",
                    &[
                        "Default",
                        "Normal",
                        "Phantom",
                        "Reference",
                        "Purchased",
                        "Inseparable",
                    ],
                    "Default",
                ),
            ],
        )],
    ),
];

fn build_sections(kind: AssemblyPanelKind) -> Vec<PanelSection> {
    ASSEMBLY_SECTIONS
        .iter()
        .find(|(entry, _)| *entry == kind)
        .map(|(_, sections)| materialize_sections(sections))
        .unwrap_or_default()
}

// SPDX-License-Identifier: GPL-2.0-only
//! Declarative `oblikovati-command-core` `PropertyPanelSpec` definitions for Wave 2
//! Assembly tools (constraints, joints, BOM, patterns, mirror, copy, in-place edit,
//! simplify, express mode, and occurrence properties; #4302).

use super::surfacing_panels::{choice, quantity, section, selector, toggle};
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
        match self {
            Self::PlaceComponent => (
                "Assembly.PlaceComponent",
                "Place Component",
                "Select a part or subassembly file and pick placement position",
            ),
            Self::FreeMove => (
                "Assembly.FreeMove",
                "Free Move",
                "Select a component occurrence and drag to translate in 3D space",
            ),
            Self::FreeRotate => (
                "Assembly.FreeRotate",
                "Free Rotate",
                "Select a component occurrence and drag to rotate about its center",
            ),
            Self::Constraint => (
                "Assembly.Constraint",
                "Place Constraint",
                "Select two mating geometries and choose Mate, Flush, Angle, Tangent, or Insert",
            ),
            Self::ConstraintSet => (
                "Assembly.ConstraintSet",
                "Constraint Set",
                "Select two coordinate systems to lock all six degrees of freedom",
            ),
            Self::Joint => (
                "Assembly.Joint",
                "Place Joint",
                "Select two joint origins and configure joint type, gap, and limits",
            ),
            Self::ComponentPattern => (
                "Assembly.ComponentPattern",
                "Pattern Components",
                "Select seed components and specify Associative, Rectangular, or Circular layout",
            ),
            Self::ComponentMirror => (
                "Assembly.ComponentMirror",
                "Mirror Components",
                "Select components and mirror plane to create mirrored or reused instances",
            ),
            Self::ComponentCopy => (
                "Assembly.ComponentCopy",
                "Copy Components",
                "Select components and choose copy, reuse, or exclude disposition",
            ),
            Self::BillOfMaterials => (
                "Assembly.BillOfMaterials",
                "Bill of Materials",
                "Inspect Structured, Parts Only, or Model Data BOM and export CSV",
            ),
            Self::Simplify => (
                "Assembly.Simplify",
                "Simplify Assembly",
                "Exclude components, fill voids, remove features, and output a simplified part",
            ),
            Self::InPlaceEdit => (
                "Assembly.InPlaceEdit",
                "Create In-Place Component",
                "Specify new component filename, template, BOM structure, and placement plane",
            ),
            Self::ExpressMode => (
                "Assembly.ExpressMode",
                "Express Mode",
                "Configure lightweight cached display threshold and Load Full toggle",
            ),
            Self::Finish => (
                "Assembly.Finish",
                "Assembly Finish",
                "Select component faces and apply appearance, coating, or surface finish",
            ),
            Self::OccurrenceProperties => (
                "Assembly.OccurrenceProperties",
                "Occurrence Properties",
                "Inspect and edit grounding, visibility, enabled, adaptive, flexible, and BOM structure",
            ),
        }
    }

    /// Canonical command ID for this assembly panel.
    pub const fn command_id(self) -> &'static str {
        self.meta().0
    }

    /// Resolve a canonical command ID back into its [`AssemblyPanelKind`].
    pub fn from_command_id(id: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|k| k.command_id() == id)
    }

    /// Human-readable panel title displayed in the docked `Properties` panel and AccessKit tree.
    pub const fn title(self) -> &'static str {
        self.meta().1
    }

    /// Status-bar and AccessKit prompt shown while the panel awaits viewport picks.
    pub const fn prompt(self) -> &'static str {
        self.meta().2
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

fn build_sections(kind: AssemblyPanelKind) -> Vec<PanelSection> {
    match kind {
        AssemblyPanelKind::PlaceComponent => vec![section(
            "place_comp",
            "Component Placement",
            vec![
                toggle("ground_first", "Ground at Origin", true),
                toggle("place_grounded", "Place Grounded", false),
            ],
        )],
        AssemblyPanelKind::FreeMove => vec![section(
            "free_move",
            "Free Move",
            vec![
                selector("occ", "Component", SelectorKind::Body, 1, Some(1)),
                quantity("dx", "Delta X", Dimension::Length, "0 mm"),
                quantity("dy", "Delta Y", Dimension::Length, "0 mm"),
                quantity("dz", "Delta Z", Dimension::Length, "0 mm"),
            ],
        )],
        AssemblyPanelKind::FreeRotate => vec![section(
            "free_rotate",
            "Free Rotate",
            vec![
                selector("occ", "Component", SelectorKind::Body, 1, Some(1)),
                quantity("angle", "Angle", Dimension::Angle, "90 deg"),
            ],
        )],
        AssemblyPanelKind::Constraint => vec![section(
            "constraint",
            "Assembly Constraint",
            vec![
                choice(
                    "type",
                    "Constraint Type",
                    &["Mate", "Flush", "Angle", "Tangent", "Insert", "Symmetry"],
                    "Mate",
                ),
                selector("first", "Selection 1", SelectorKind::Face, 1, Some(1)),
                selector("second", "Selection 2", SelectorKind::Face, 1, Some(1)),
                quantity("offset", "Offset / Angle", Dimension::Length, "0 mm"),
                toggle("predict_offset", "Predict Offset and Orientation", false),
            ],
        )],
        AssemblyPanelKind::ConstraintSet => vec![section(
            "constraint_set",
            "UCS Constraint Set",
            vec![
                selector("ucs_a", "First UCS", SelectorKind::WorkPlane, 1, Some(1)),
                selector("ucs_b", "Second UCS", SelectorKind::WorkPlane, 1, Some(1)),
                toggle("show_preview", "Show Preview", true),
            ],
        )],
        AssemblyPanelKind::Joint => vec![section(
            "joint",
            "Assembly Joint",
            vec![
                choice(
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
                selector("origin_a", "Origin 1", SelectorKind::Face, 1, Some(1)),
                selector("origin_b", "Origin 2", SelectorKind::Face, 1, Some(1)),
                quantity("gap", "Gap", Dimension::Length, "0 mm"),
                toggle("flip", "Invert Alignment", false),
            ],
        )],
        AssemblyPanelKind::ComponentPattern => vec![section(
            "comp_pattern",
            "Pattern Components",
            vec![
                choice(
                    "mode",
                    "Pattern Mode",
                    &["Associative", "Rectangular", "Circular"],
                    "Rectangular",
                ),
                selector("seeds", "Components", SelectorKind::Body, 1, None),
                quantity("count", "Column Count", Dimension::Unitless, "2"),
                quantity("spacing", "Column Spacing", Dimension::Length, "20 mm"),
            ],
        )],
        AssemblyPanelKind::ComponentMirror => vec![section(
            "comp_mirror",
            "Mirror Components",
            vec![
                selector("components", "Components", SelectorKind::Body, 1, None),
                selector("plane", "Mirror Plane", SelectorKind::WorkPlane, 1, Some(1)),
                toggle("reuse_standard", "Reuse Standard Content", true),
            ],
        )],
        AssemblyPanelKind::ComponentCopy => vec![section(
            "comp_copy",
            "Copy Components",
            vec![
                selector("components", "Components", SelectorKind::Body, 1, None),
                choice(
                    "action",
                    "Default Action",
                    &["Copy", "Reuse", "Exclude"],
                    "Copy",
                ),
                toggle("preserve_constraints", "Preserve Relationships", true),
            ],
        )],
        AssemblyPanelKind::BillOfMaterials => vec![section(
            "bom",
            "Bill of Materials",
            vec![
                choice(
                    "view",
                    "BOM View",
                    &["Model Data", "Structured", "Parts Only"],
                    "Structured",
                ),
                toggle("merge_pn", "Enable Row Merge on Part Number", true),
            ],
        )],
        AssemblyPanelKind::Simplify => vec![section(
            "simplify",
            "Simplify Assembly",
            vec![
                choice(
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
                toggle("remove_holes", "Remove Holes", false),
                toggle("remove_fillets", "Remove Fillets", false),
                toggle("fill_voids", "Fill Internal Voids", true),
            ],
        )],
        AssemblyPanelKind::InPlaceEdit => vec![section(
            "in_place",
            "Create In-Place Component",
            vec![
                choice(
                    "bom_struct",
                    "Default BOM Structure",
                    &["Normal", "Phantom", "Reference", "Purchased", "Inseparable"],
                    "Normal",
                ),
                toggle(
                    "constrain_sketch",
                    "Constrain Sketch Plane to Selected Face",
                    true,
                ),
            ],
        )],
        AssemblyPanelKind::ExpressMode => vec![section(
            "express",
            "Express Mode",
            vec![
                toggle("enable_express", "Enable Express Mode", true),
                quantity(
                    "threshold",
                    "Unique File Threshold",
                    Dimension::Unitless,
                    "500",
                ),
            ],
        )],
        AssemblyPanelKind::Finish => vec![section(
            "finish",
            "Assembly Finish",
            vec![
                selector("faces", "Included Faces", SelectorKind::Face, 1, None),
                choice(
                    "finish_type",
                    "Finish Type",
                    &["Appearance", "Material Coating", "Surface Texture", "Paint"],
                    "Appearance",
                ),
            ],
        )],
        AssemblyPanelKind::OccurrenceProperties => vec![section(
            "occ_props",
            "Occurrence State",
            vec![
                toggle("grounded", "Grounded", false),
                toggle("visible", "Visible", true),
                toggle("enabled", "Enabled", true),
                toggle("flexible", "Flexible", false),
                choice(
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
    }
}

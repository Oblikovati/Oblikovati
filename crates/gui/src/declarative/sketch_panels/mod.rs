// SPDX-License-Identifier: GPL-2.0-only
//! Declarative 2D Sketch interactive viewport tools, HUD placement fields,
//! constraint/DOF glyph toggles, and property panel hooks wired from `DesktopRuntime` (#4306).

/// 2D Sketch interactive tool and property panel kinds wired to `DesktopRuntime`.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum SketchPanelKind {
    Line,
    Rectangle,
    Circle,
    Arc,
    Ellipse,
    Polygon,
    Slot,
    Spline,
    Point,
    Fillet,
    Chamfer,
    Trim,
    Extend,
    Split,
    Offset,
    Mirror,
    Move,
    Copy,
    Rotate,
    Scale,
    Stretch,
    RectangularPattern,
    CircularPattern,
    CreateBlock,
    PlaceBlock,
    Text,
    EquationCurve,
    ProjectGeometry,
    DimensionProperties,
    ConstraintGlyphs,
    DofGlyphs,
}

const SKETCH_PANEL_META: &[(SketchPanelKind, &str, &str, &str)] = &[
    (
        SketchPanelKind::Line,
        "Sketch.Line",
        "Line",
        "Click start point for line",
    ),
    (
        SketchPanelKind::Rectangle,
        "Sketch.Rectangle",
        "Rectangle",
        "Click first corner of rectangle",
    ),
    (
        SketchPanelKind::Circle,
        "Sketch.Circle",
        "Circle",
        "Click center point of circle",
    ),
    (
        SketchPanelKind::Arc,
        "Sketch.ThreePointArc",
        "Arc",
        "Click start point of arc",
    ),
    (
        SketchPanelKind::Ellipse,
        "Sketch.Ellipse",
        "Ellipse",
        "Click center point of ellipse",
    ),
    (
        SketchPanelKind::Polygon,
        "Sketch.Polygon",
        "Polygon",
        "Click center point of polygon",
    ),
    (
        SketchPanelKind::Slot,
        "Sketch.StraightSlot",
        "Slot",
        "Click first center point of slot",
    ),
    (
        SketchPanelKind::Spline,
        "Sketch.Spline",
        "Spline",
        "Click fit points for spline",
    ),
    (
        SketchPanelKind::Point,
        "Sketch.Point",
        "Point",
        "Click to place sketch point",
    ),
    (
        SketchPanelKind::Fillet,
        "Sketch.Fillet",
        "Fillet",
        "Select two sketch curves to fillet",
    ),
    (
        SketchPanelKind::Chamfer,
        "Sketch.Chamfer",
        "Chamfer",
        "Select two sketch curves to chamfer",
    ),
    (
        SketchPanelKind::Trim,
        "Sketch.Trim",
        "Trim",
        "Click curve segment to trim",
    ),
    (
        SketchPanelKind::Extend,
        "Sketch.Extend",
        "Extend",
        "Click curve end to extend",
    ),
    (
        SketchPanelKind::Split,
        "Sketch.Split",
        "Split",
        "Click curve to split at intersection",
    ),
    (
        SketchPanelKind::Offset,
        "Sketch.Offset",
        "Offset",
        "Select sketch loop or curve to offset",
    ),
    (
        SketchPanelKind::Mirror,
        "Sketch.Mirror",
        "Mirror",
        "Select sketch geometry and mirror line",
    ),
    (
        SketchPanelKind::Move,
        "Sketch.Move",
        "Move",
        "Select geometry and base point to move",
    ),
    (
        SketchPanelKind::Copy,
        "Sketch.Copy",
        "Copy",
        "Select geometry and base point to copy",
    ),
    (
        SketchPanelKind::Rotate,
        "Sketch.Rotate",
        "Rotate",
        "Select geometry and center point to rotate",
    ),
    (
        SketchPanelKind::Scale,
        "Sketch.Scale",
        "Scale",
        "Select geometry and base point to scale",
    ),
    (
        SketchPanelKind::Stretch,
        "Sketch.Stretch",
        "Stretch",
        "Select geometry and base point to stretch",
    ),
    (
        SketchPanelKind::RectangularPattern,
        "Sketch.RectangularPattern",
        "Rectangular Pattern",
        "Select geometry and pattern directions",
    ),
    (
        SketchPanelKind::CircularPattern,
        "Sketch.CircularPattern",
        "Circular Pattern",
        "Select geometry and pattern axis",
    ),
    (
        SketchPanelKind::CreateBlock,
        "Sketch.CreateBlock",
        "Create Block",
        "Select geometry for sketch block",
    ),
    (
        SketchPanelKind::PlaceBlock,
        "Sketch.PlaceBlock",
        "Place Block",
        "Click to place sketch block instance",
    ),
    (
        SketchPanelKind::Text,
        "Sketch.Text",
        "Text",
        "Click insertion point for sketch text",
    ),
    (
        SketchPanelKind::EquationCurve,
        "Sketch.EquationCurve",
        "Equation Curve",
        "Enter parametric equations and domain",
    ),
    (
        SketchPanelKind::ProjectGeometry,
        "Sketch.ProjectGeometry",
        "Project Geometry",
        "Select edges, vertices, or faces to project",
    ),
    (
        SketchPanelKind::DimensionProperties,
        "Sketch.DimensionProperties",
        "Dimension Properties",
        "Edit dimension expression, tolerance, or driven state",
    ),
    (
        SketchPanelKind::ConstraintGlyphs,
        "Sketch.ConstraintGlyphs",
        "Constraint Visibility",
        "Toggle 2D sketch constraint glyphs in viewport",
    ),
    (
        SketchPanelKind::DofGlyphs,
        "Sketch.DofGlyphs",
        "Degrees of Freedom",
        "Toggle 2D sketch degree-of-freedom glyphs in viewport",
    ),
];

const _: () = assert!(SKETCH_PANEL_META.len() == SketchPanelKind::ALL.len());

impl SketchPanelKind {
    /// Complete ordered catalog of all 31 declarative 2D Sketch panel kinds.
    pub const ALL: &'static [Self] = &[
        Self::Line,
        Self::Rectangle,
        Self::Circle,
        Self::Arc,
        Self::Ellipse,
        Self::Polygon,
        Self::Slot,
        Self::Spline,
        Self::Point,
        Self::Fillet,
        Self::Chamfer,
        Self::Trim,
        Self::Extend,
        Self::Split,
        Self::Offset,
        Self::Mirror,
        Self::Move,
        Self::Copy,
        Self::Rotate,
        Self::Scale,
        Self::Stretch,
        Self::RectangularPattern,
        Self::CircularPattern,
        Self::CreateBlock,
        Self::PlaceBlock,
        Self::Text,
        Self::EquationCurve,
        Self::ProjectGeometry,
        Self::DimensionProperties,
        Self::ConstraintGlyphs,
        Self::DofGlyphs,
    ];

    /// Canonical command ID for this 2D Sketch panel or interactive tool.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::SketchPanelKind;
    /// assert_eq!(SketchPanelKind::Line.command_id(), "Sketch.Line");
    /// ```
    pub const fn command_id(self) -> &'static str {
        SKETCH_PANEL_META[self as usize].1
    }

    /// Resolve a canonical command ID back into its [`SketchPanelKind`].
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::SketchPanelKind;
    /// assert_eq!(
    ///     SketchPanelKind::from_command_id("Sketch.Offset"),
    ///     Some(SketchPanelKind::Offset)
    /// );
    /// ```
    pub fn from_command_id(id: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|k| k.command_id() == id)
    }

    /// Human-readable panel title displayed in the docked `Properties` panel and AccessKit tree.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::SketchPanelKind;
    /// assert_eq!(SketchPanelKind::Mirror.title(), "Mirror");
    /// ```
    pub const fn title(self) -> &'static str {
        SKETCH_PANEL_META[self as usize].2
    }

    /// Status-bar and AccessKit prompt shown while the sketch tool awaits viewport picks.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::SketchPanelKind;
    /// assert!(!SketchPanelKind::Circle.viewport_prompt().is_empty());
    /// ```
    pub const fn viewport_prompt(self) -> &'static str {
        SKETCH_PANEL_META[self as usize].3
    }

    /// Build a complete, non-empty declarative [`oblikovati_command_core::PropertyPanelSpec`]
    /// with typed controls for this 2D Sketch tool panel.
    ///
    /// # Example
    /// ```
    /// use oblikovati_command_core::ToolLaunchMode;
    /// use oblikovati_gui::SketchPanelKind;
    /// let spec = SketchPanelKind::Offset.default_panel_spec(ToolLaunchMode::Create);
    /// assert!(!spec.sections.is_empty());
    /// ```
    pub fn default_panel_spec(
        self,
        mode: oblikovati_command_core::ToolLaunchMode,
    ) -> oblikovati_command_core::PropertyPanelSpec {
        spec::build_panel_spec(self, mode)
    }
}

mod hud_focus;
mod interaction;
mod spec;
pub use interaction::{
    SketchHudField, SketchPanelInteraction, SketchViewportAction, format_panel_value,
};

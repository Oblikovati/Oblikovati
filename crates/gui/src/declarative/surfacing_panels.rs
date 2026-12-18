// SPDX-License-Identifier: GPL-2.0-only
//! Declarative surfacing and visual-diagnostic panel descriptors for `DesktopRuntime` (#4304).
//! Feature `PropertyPanelSpec` catalogs remain owned by `oblikovati-part` per ADR-0048;
//! viewport-only diagnostic panels (`Zebra Analysis`, `Curvature Comb`) supply declarative specs here.

use oblikovati_command_core::{PanelControlSpec, PanelSection, PropertyPanelSpec, SelectorKind};
use oblikovati_foundation::Dimension;

/// Declarative surfacing & diagnostic panel kinds wired into `DesktopRuntime`.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum SurfacingPanelKind {
    BoundaryPatch,
    Trim,
    Extend,
    Stitch,
    Sculpt,
    Ruled,
    ReplaceFace,
    DeleteFace,
    ThickenOffset,
    ZebraAnalysis,
    CurvatureComb,
    FreeformBox,
    FreeformPlane,
    FreeformQuadBall,
}

struct SurfacingPanelMeta {
    kind: SurfacingPanelKind,
    command_id: &'static str,
    slice_command_id: &'static str,
    aliases: &'static [&'static str],
    title: &'static str,
    prompt: &'static str,
    diagnostic: bool,
}

const SURFACING_PANEL_META: &[SurfacingPanelMeta] = &[
    SurfacingPanelMeta {
        kind: SurfacingPanelKind::BoundaryPatch,
        command_id: "Surface.Patch",
        slice_command_id: "Surface.BoundaryPatch",
        aliases: &["Surface.BoundaryPatch"],
        title: "Boundary Patch",
        prompt: "Select closed boundary edges for Boundary Patch",
        diagnostic: false,
    },
    SurfacingPanelMeta {
        kind: SurfacingPanelKind::Trim,
        command_id: "Surface.Trim",
        slice_command_id: "Surface.Trim",
        aliases: &[],
        title: "Trim Surface",
        prompt: "Select cutting tool then surface regions to remove",
        diagnostic: false,
    },
    SurfacingPanelMeta {
        kind: SurfacingPanelKind::Extend,
        command_id: "Surface.Extend",
        slice_command_id: "Surface.Extend",
        aliases: &[],
        title: "Extend Surface",
        prompt: "Select surface boundary edges to extend",
        diagnostic: false,
    },
    SurfacingPanelMeta {
        kind: SurfacingPanelKind::Stitch,
        command_id: "Surface.Stitch",
        slice_command_id: "Surface.Stitch",
        aliases: &[],
        title: "Stitch Surface",
        prompt: "Select surface bodies to stitch",
        diagnostic: false,
    },
    SurfacingPanelMeta {
        kind: SurfacingPanelKind::Sculpt,
        command_id: "Surface.Sculpt",
        slice_command_id: "Modify.Sculpt",
        aliases: &["Modify.Sculpt"],
        title: "Sculpt",
        prompt: "Select bounding surfaces to sculpt a solid",
        diagnostic: false,
    },
    SurfacingPanelMeta {
        kind: SurfacingPanelKind::Ruled,
        command_id: "Surface.Ruled",
        slice_command_id: "Surface.RuledSurface",
        aliases: &["Surface.RuledSurface"],
        title: "Ruled Surface",
        prompt: "Select edges or curves for Ruled Surface",
        diagnostic: false,
    },
    SurfacingPanelMeta {
        kind: SurfacingPanelKind::ReplaceFace,
        command_id: "Surface.ReplaceFace",
        slice_command_id: "Modify.ReplaceFace",
        aliases: &["Modify.ReplaceFace"],
        title: "Replace Face",
        prompt: "Select existing faces and replacement surface",
        diagnostic: false,
    },
    SurfacingPanelMeta {
        kind: SurfacingPanelKind::DeleteFace,
        command_id: "Surface.DeleteFace",
        slice_command_id: "Modify.DeleteFace",
        aliases: &["Modify.DeleteFace"],
        title: "Delete Face",
        prompt: "Select faces to delete",
        diagnostic: false,
    },
    SurfacingPanelMeta {
        kind: SurfacingPanelKind::ThickenOffset,
        command_id: "Surface.ThickenOffset",
        slice_command_id: "Modify.ThickenOffset",
        aliases: &["Modify.ThickenOffset", "Surface.Offset"],
        title: "Thicken / Offset",
        prompt: "Select faces or quilt to thicken or offset",
        diagnostic: false,
    },
    SurfacingPanelMeta {
        kind: SurfacingPanelKind::ZebraAnalysis,
        command_id: "Surface.ZebraAnalysis",
        slice_command_id: "Surface.ZebraAnalysis",
        aliases: &["Inspect.ZebraAnalysis"],
        title: "Zebra Analysis",
        prompt: "Inspect surface continuity with zebra stripes",
        diagnostic: true,
    },
    SurfacingPanelMeta {
        kind: SurfacingPanelKind::CurvatureComb,
        command_id: "Surface.CurvatureComb",
        slice_command_id: "Surface.CurvatureComb",
        aliases: &["Inspect.CurvatureComb"],
        title: "Curvature Comb",
        prompt: "Select curves or edges to display curvature comb",
        diagnostic: true,
    },
    SurfacingPanelMeta {
        kind: SurfacingPanelKind::FreeformBox,
        command_id: "Freeform.Box",
        slice_command_id: "Freeform.Box",
        aliases: &[],
        title: "Freeform Box",
        prompt: "Specify box origin and dimensions",
        diagnostic: false,
    },
    SurfacingPanelMeta {
        kind: SurfacingPanelKind::FreeformPlane,
        command_id: "Freeform.Plane",
        slice_command_id: "Freeform.Plane",
        aliases: &[],
        title: "Freeform Plane",
        prompt: "Specify plane origin, width, and height",
        diagnostic: false,
    },
    SurfacingPanelMeta {
        kind: SurfacingPanelKind::FreeformQuadBall,
        command_id: "Freeform.QuadBall",
        slice_command_id: "Freeform.QuadBall",
        aliases: &[],
        title: "Freeform Quadball",
        prompt: "Specify center and radius for Quadball",
        diagnostic: false,
    },
];

const _: () = {
    assert!(SURFACING_PANEL_META.len() == SurfacingPanelKind::ALL.len());
    let mut i = 0;
    while i < SURFACING_PANEL_META.len() {
        assert!(SURFACING_PANEL_META[i].kind as usize == i);
        i += 1;
    }
};

impl SurfacingPanelKind {
    /// Complete ordered list of every declarative surfacing and diagnostic panel kind.
    pub const ALL: &'static [Self] = &[
        Self::BoundaryPatch,
        Self::Trim,
        Self::Extend,
        Self::Stitch,
        Self::Sculpt,
        Self::Ruled,
        Self::ReplaceFace,
        Self::DeleteFace,
        Self::ThickenOffset,
        Self::ZebraAnalysis,
        Self::CurvatureComb,
        Self::FreeformBox,
        Self::FreeformPlane,
        Self::FreeformQuadBall,
    ];

    /// Primary surfacing command ID for this panel.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::SurfacingPanelKind;
    /// assert_eq!(SurfacingPanelKind::BoundaryPatch.command_id(), "Surface.Patch");
    /// ```
    pub const fn command_id(self) -> &'static str {
        SURFACING_PANEL_META[self as usize].command_id
    }

    /// Canonical `oblikovati-part` vertical-slice command ID backing this panel.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::SurfacingPanelKind;
    /// assert_eq!(
    ///     SurfacingPanelKind::BoundaryPatch.slice_command_id(),
    ///     "Surface.BoundaryPatch"
    /// );
    /// ```
    pub const fn slice_command_id(self) -> &'static str {
        SURFACING_PANEL_META[self as usize].slice_command_id
    }

    /// Resolve a canonical command ID or alias into its [`SurfacingPanelKind`].
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::SurfacingPanelKind;
    /// assert_eq!(
    ///     SurfacingPanelKind::from_command_id("Surface.ZebraAnalysis"),
    ///     Some(SurfacingPanelKind::ZebraAnalysis)
    /// );
    /// ```
    pub fn from_command_id(id: &str) -> Option<Self> {
        SURFACING_PANEL_META
            .iter()
            .find(|m| m.command_id == id || m.aliases.contains(&id))
            .map(|m| m.kind)
    }

    /// Human-readable panel title displayed in the docked `Properties` panel.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::SurfacingPanelKind;
    /// assert_eq!(SurfacingPanelKind::ZebraAnalysis.title(), "Zebra Analysis");
    /// ```
    pub const fn title(self) -> &'static str {
        SURFACING_PANEL_META[self as usize].title
    }

    /// Status-bar and AccessKit prompt shown while this panel is active.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::SurfacingPanelKind;
    /// assert!(!SurfacingPanelKind::Trim.viewport_prompt().is_empty());
    /// ```
    pub const fn viewport_prompt(self) -> &'static str {
        SURFACING_PANEL_META[self as usize].prompt
    }

    /// Return `true` for viewport-only visual-analysis diagnostic panels.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::SurfacingPanelKind;
    /// assert!(SurfacingPanelKind::CurvatureComb.is_diagnostic());
    /// assert!(!SurfacingPanelKind::Trim.is_diagnostic());
    /// ```
    pub const fn is_diagnostic(self) -> bool {
        SURFACING_PANEL_META[self as usize].diagnostic
    }

    /// Build the declarative [`PropertyPanelSpec`] for viewport diagnostic panels.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::SurfacingPanelKind;
    /// assert!(SurfacingPanelKind::ZebraAnalysis.diagnostic_panel_spec().is_some());
    /// assert!(SurfacingPanelKind::Trim.diagnostic_panel_spec().is_none());
    /// ```
    pub fn diagnostic_panel_spec(self) -> Option<PropertyPanelSpec> {
        match self {
            Self::ZebraAnalysis => Some(zebra_analysis_panel_spec()),
            Self::CurvatureComb => Some(curvature_comb_panel_spec()),
            _ => None,
        }
    }

    /// Build a standalone declarative [`PropertyPanelSpec`] for surfacing panels not backed by a
    /// `PartFeatureKind` slice (diagnostic overlays and `Surface.Stitch`).
    pub fn standalone_panel_spec(self) -> Option<PropertyPanelSpec> {
        match self {
            Self::Stitch => Some(stitch_panel_spec()),
            other => other.diagnostic_panel_spec(),
        }
    }
}

fn stitch_panel_spec() -> PropertyPanelSpec {
    let mut spec = PropertyPanelSpec::new("Surface.Stitch", "Stitch Surface");
    let controls = vec![
        body_selector("surfaces", "Surfaces"),
        length_qty("tolerance", "Tolerance", "0.01 cm"),
        toggle_control("maintainAsSurface", "Maintain as Surface", false),
    ];
    spec.sections
        .push(panel_section("stitch_settings", "Stitch", controls));
    spec
}

fn body_selector(id: &str, label: &str) -> PanelControlSpec {
    PanelControlSpec::Selector {
        id: id.into(),
        label: label.into(),
        kind: SelectorKind::Body,
        min_count: 1,
        max_count: None,
        selected_count: 0,
    }
}

fn length_qty(id: &str, label: &str, expression: &str) -> PanelControlSpec {
    PanelControlSpec::QuantityInput {
        id: id.into(),
        label: label.into(),
        dimension: Dimension::Length,
        expression: expression.into(),
        parameter_menu: false,
    }
}

fn zebra_analysis_panel_spec() -> PropertyPanelSpec {
    let mut spec = PropertyPanelSpec::new("Surface.ZebraAnalysis", "Zebra Analysis");
    let controls = vec![
        enum_control(
            "direction",
            "Direction",
            &["Horizontal", "Vertical", "Radial"],
            "Horizontal",
        ),
        unitless_qty("repeats", "Repeats", "4"),
        unitless_qty("thickness", "Stripe Thickness", "0.5"),
    ];
    spec.sections
        .push(panel_section("zebra_settings", "Stripe Settings", controls));
    spec
}

fn curvature_comb_panel_spec() -> PropertyPanelSpec {
    let mut spec = PropertyPanelSpec::new("Surface.CurvatureComb", "Curvature Comb");
    let controls = vec![
        edge_selector("curves", "Curves / Edges"),
        unitless_qty("scale", "Comb Scale", "1.0"),
        unitless_qty("samples", "Sample Density", "32"),
        toggle_control("envelope", "Show Envelope", true),
    ];
    spec.sections
        .push(panel_section("comb_settings", "Comb Settings", controls));
    spec
}

fn panel_section(id: &str, title: &str, controls: Vec<PanelControlSpec>) -> PanelSection {
    PanelSection {
        id: id.into(),
        title: title.into(),
        collapsed: false,
        controls,
    }
}

fn enum_control(id: &str, label: &str, options: &[&str], selected: &str) -> PanelControlSpec {
    PanelControlSpec::EnumChoice {
        id: id.into(),
        label: label.into(),
        options: options.iter().map(|s| (*s).to_owned()).collect(),
        selected: selected.into(),
        radio: false,
    }
}

fn unitless_qty(id: &str, label: &str, expression: &str) -> PanelControlSpec {
    PanelControlSpec::QuantityInput {
        id: id.into(),
        label: label.into(),
        dimension: Dimension::Unitless,
        expression: expression.into(),
        parameter_menu: false,
    }
}

fn edge_selector(id: &str, label: &str) -> PanelControlSpec {
    PanelControlSpec::Selector {
        id: id.into(),
        label: label.into(),
        kind: SelectorKind::Edge,
        min_count: 1,
        max_count: None,
        selected_count: 0,
    }
}

fn toggle_control(id: &str, label: &str, checked: bool) -> PanelControlSpec {
    PanelControlSpec::Toggle {
        id: id.into(),
        label: label.into(),
        checked,
    }
}

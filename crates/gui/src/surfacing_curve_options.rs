// SPDX-License-Identifier: GPL-2.0-only
//! Typed Class-A surfacing option-window models for Curves, Curve Fillet, CV Edit,
//! and Symmetric Modeling (M49 Step 9A; #4249, #4250, #4261).

use crate::SURFACING_OPTION_BUTTONS;

/// Option window state for New CV Curve (`new-cv-curve-03`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NewCvCurveOptionsWindow {
    pub open: bool,
    pub knot_spacing: &'static str,
    pub curve_degree: usize,
    pub progressive_degree: bool,
    pub pivot_position: &'static str,
}

impl Default for NewCvCurveOptionsWindow {
    fn default() -> Self {
        Self {
            open: false,
            knot_spacing: "Chord",
            curve_degree: 3,
            progressive_degree: true,
            pivot_position: "First CV",
        }
    }
}

impl NewCvCurveOptionsWindow {
    pub const TITLE: &'static str = "New CV Curve Options";
    pub const SETTINGS: [&'static str; 8] = [
        "Knot Spacing",
        "Chord",
        "Uniform",
        "Curve Degree",
        "Progressive Degree",
        "Pivot Position",
        "Origin",
        "First CV",
    ];

    pub fn open_default() -> Self {
        Self {
            open: true,
            ..Self::default()
        }
    }

    pub fn title(&self) -> &'static str {
        Self::TITLE
    }

    pub fn exposed_settings(&self) -> &'static [&'static str] {
        &Self::SETTINGS
    }
}

/// Modal option window state for New Edit Point Curve (`new-edit-point-curve-02`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NewEditPointCurveOptionsWindow {
    pub open: bool,
    pub knot_spacing: &'static str,
    pub curve_degree: usize,
    pub pivot_position: &'static str,
    pub create_guidelines: bool,
    pub show_pick_chooser: bool,
}

impl Default for NewEditPointCurveOptionsWindow {
    fn default() -> Self {
        Self {
            open: false,
            knot_spacing: "Chord",
            curve_degree: 3,
            pivot_position: "First CV",
            create_guidelines: false,
            show_pick_chooser: false,
        }
    }
}

impl NewEditPointCurveOptionsWindow {
    pub const TITLE: &'static str = "New Edit Point Curve Options";
    pub const KNOT_SPACINGS: [&'static str; 2] = ["Chord", "Uniform"];
    pub const CURVE_DEGREES: [usize; 5] = [1, 2, 3, 5, 7];
    pub const PIVOT_POSITIONS: [&'static str; 5] = [
        "Origin",
        "Curve Center",
        "First CV",
        "Bounding Box Center",
        "Last CV",
    ];
    pub const VIEWPORT_BUTTON: &'static str = "Next Curve";
    pub const PROMPT: &'static str = "Enter new edit point position (x,y,z) (ABS).";

    pub fn open_default() -> Self {
        Self {
            open: true,
            ..Self::default()
        }
    }

    pub fn title(&self) -> &'static str {
        Self::TITLE
    }
}

/// Control window state for Curve Fillet (`curve-fillet-02`).
#[derive(Clone, Debug, PartialEq)]
pub struct CurveFilletOptionsWindow {
    pub open: bool,
    pub construction_type: &'static str,
    pub section_type: &'static str,
    pub specify: &'static str,
    pub center_radius: f64,
    pub form_factor: f64,
    pub fillet_plane: &'static str,
    pub explicit_control: bool,
    pub trim_type: &'static str,
    pub auto_update: bool,
    pub curvature_comb: bool,
    pub create_history: bool,
    pub create_metadata: bool,
}

impl Default for CurveFilletOptionsWindow {
    fn default() -> Self {
        Self {
            open: false,
            construction_type: "Radius",
            section_type: "G1 Tangent",
            specify: "Center radius",
            center_radius: 5.0,
            form_factor: 1.0,
            fillet_plane: "Automatic",
            explicit_control: false,
            trim_type: "Off",
            auto_update: false,
            curvature_comb: false,
            create_history: true,
            create_metadata: true,
        }
    }
}

impl CurveFilletOptionsWindow {
    pub const TITLE: &'static str = "Curve Fillet Control";
    pub const BUTTONS: [&'static str; 4] = ["Reset", "Update", "Undo All", "Next"];
    pub const PROMPT: &'static str = "Select curve on the fillet side.";

    pub fn open_default() -> Self {
        Self {
            open: true,
            ..Self::default()
        }
    }

    pub fn title(&self) -> &'static str {
        Self::TITLE
    }

    pub fn buttons(&self) -> &'static [&'static str] {
        &Self::BUTTONS
    }
}

/// Control window state for Transform CV (`transform-cv-02`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TransformCvOptionsWindow {
    pub open: bool,
    pub transform: &'static str,
    pub mode: &'static str,
    pub pick_type: &'static str,
    pub lock_x: bool,
    pub lock_y: bool,
    pub lock_z: bool,
    pub mouse_sensitivity: u32,
}

impl Default for TransformCvOptionsWindow {
    fn default() -> Self {
        Self {
            open: false,
            transform: "Move",
            mode: "XYZ",
            pick_type: "CV",
            lock_x: false,
            lock_y: false,
            lock_z: false,
            mouse_sensitivity: 1,
        }
    }
}

impl TransformCvOptionsWindow {
    pub const TITLE: &'static str = "Transform-CV";
    pub const TRANSFORMS: [&'static str; 6] = [
        "Move",
        "Rotate",
        "Scale",
        "Non P Scale",
        "Pivot",
        "Prop Mod",
    ];
    pub const MODES: [&'static str; 6] = ["XYZ", "NUV", "Slide", "Project", "Parallel", "View"];
    pub const PICK_TYPES: [&'static str; 4] = ["CV", "Edge", "Edge Loop", "Face"];
    pub const SENSITIVITY_PRESETS: [u32; 4] = [1, 5, 10, 50];
    pub const PROMPT: &'static str = "Enter SCALES (x, y, z) (ABS) or drag.";

    pub fn open_default() -> Self {
        Self {
            open: true,
            ..Self::default()
        }
    }

    pub fn title(&self) -> &'static str {
        Self::TITLE
    }
}

/// Modal option window state for Move CV Normal (`move-cv-normal-02`).
#[derive(Clone, Debug, PartialEq)]
pub struct MoveCvNormalOptionsWindow {
    pub open: bool,
    pub mouse_sensitivity: f64,
    pub has_slider: bool,
}

impl Default for MoveCvNormalOptionsWindow {
    fn default() -> Self {
        Self {
            open: false,
            mouse_sensitivity: 0.025,
            has_slider: true,
        }
    }
}

impl MoveCvNormalOptionsWindow {
    pub const TITLE: &'static str = "Move CV Normal Options";

    pub fn open_default() -> Self {
        Self {
            open: true,
            ..Self::default()
        }
    }

    pub fn title(&self) -> &'static str {
        Self::TITLE
    }

    pub fn buttons(&self) -> &'static [&'static str] {
        &SURFACING_OPTION_BUTTONS
    }
}

/// Option window state for Symmetric Modeling (`symmetric-modeling-02`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SymmetricModelingOptionsWindow {
    pub open: bool,
    pub show_plane: bool,
}

impl Default for SymmetricModelingOptionsWindow {
    fn default() -> Self {
        Self {
            open: false,
            show_plane: true,
        }
    }
}

impl SymmetricModelingOptionsWindow {
    pub const TITLE: &'static str = "Symmetric Modeling Options";
    pub const PROMPT: &'static str =
        "Select curves, surfaces or subdivs for Symmetric Modeling constraint.";

    pub fn open_default() -> Self {
        Self {
            open: true,
            ..Self::default()
        }
    }

    pub fn title(&self) -> &'static str {
        Self::TITLE
    }
}

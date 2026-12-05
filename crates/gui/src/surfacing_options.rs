// SPDX-License-Identifier: GPL-2.0-only
//! Typed Class-A surfacing option-window models and defaults (M49 Step 8C, #4248, #4253, #4261).

use crate::GuiConstructionPlaneMode;

#[path = "surfacing_curve_options.rs"]
mod curve_options;
pub use curve_options::*;

#[path = "surfacing_option_catalog/mod.rs"]
mod option_catalog;
pub use option_catalog::{
    SurfacingOptionWindowSpec, surfacing_option_catalog, surfacing_option_window,
};

#[path = "surfacing_studio_options.rs"]
mod studio_options;
pub use studio_options::*;

/// Shared footer buttons for unified Class-A surfacing Properties panels.
pub const SURFACING_OPTION_BUTTONS: [&str; 4] = ["OK", "Apply and create new", "Cancel", "Reset"];

/// Observed picking prompt for Pick CV (`pick-cv-02`).
pub const PICK_CV_PROMPT: &str =
    "Use mouse to pick/unpick. [Left] Toggle | [Middle] Add | [Right] Unpick.";

/// Creation type order in the Construction Plane Options window (`construction-plane-02`).
pub const CONSTRUCTION_PLANE_MODES: [(&str, GuiConstructionPlaneMode); 5] = [
    ("View", GuiConstructionPlaneMode::View),
    ("Slice", GuiConstructionPlaneMode::Slice),
    ("3 Pt", GuiConstructionPlaneMode::ThreePoint),
    ("Geom", GuiConstructionPlaneMode::Geom),
    ("World", GuiConstructionPlaneMode::World),
];

/// Modal option window state for Construction Plane (`construction-plane-02`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConstructionPlaneOptionsWindow {
    pub open: bool,
    pub show_name: bool,
    pub creation_type: GuiConstructionPlaneMode,
}

impl Default for ConstructionPlaneOptionsWindow {
    fn default() -> Self {
        Self {
            open: false,
            show_name: true,
            creation_type: GuiConstructionPlaneMode::View,
        }
    }
}

impl ConstructionPlaneOptionsWindow {
    pub const TITLE: &'static str = "Construction Plane Options";

    pub fn open_default() -> Self {
        Self {
            open: true,
            ..Self::default()
        }
    }

    pub fn reset(&mut self) {
        let was_open = self.open;
        *self = Self::default();
        self.open = was_open;
    }

    pub fn title(&self) -> &'static str {
        Self::TITLE
    }

    pub fn buttons(&self) -> &'static [&'static str] {
        &SURFACING_OPTION_BUTTONS
    }

    pub fn creation_type_labels(&self) -> [&'static str; 5] {
        CONSTRUCTION_PLANE_MODES.map(|(label, _)| label)
    }
}

/// Modal option window state for Pick CV (`pick-cv-02`).
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct PickCvOptionsWindow {
    pub open: bool,
    pub use_lasso: bool,
}

impl PickCvOptionsWindow {
    pub const TITLE: &'static str = "Pick CV Options";

    pub fn open_default() -> Self {
        Self {
            open: true,
            use_lasso: false,
        }
    }

    pub fn reset(&mut self) {
        self.use_lasso = false;
    }

    pub fn title(&self) -> &'static str {
        Self::TITLE
    }

    pub fn buttons(&self) -> &'static [&'static str] {
        &SURFACING_OPTION_BUTTONS
    }

    pub fn picking_prompt(&self) -> &'static str {
        PICK_CV_PROMPT
    }
}

/// Trim Surface option window state (`trim-surface-class-a-03`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TrimSurfaceOptionsWindow {
    pub open: bool,
    pub trim_3d: bool,
    pub create_history: bool,
    pub extend: bool,
    pub project: bool,
    pub intersect: bool,
    pub auto_mode: bool,
    pub selected_mode: bool,
}

impl Default for TrimSurfaceOptionsWindow {
    fn default() -> Self {
        Self {
            open: false,
            trim_3d: false,
            create_history: true,
            extend: false,
            project: true,
            intersect: false,
            auto_mode: true,
            selected_mode: false,
        }
    }
}

impl TrimSurfaceOptionsWindow {
    pub const TITLE: &'static str = "Trim Surface Options";
    pub const SETTINGS: [&'static str; 7] = [
        "3D Trimming",
        "Method",
        "Project",
        "Intersect",
        "Extend",
        "Auto",
        "Selected",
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

    pub fn buttons(&self) -> &'static [&'static str] {
        &SURFACING_OPTION_BUTTONS
    }
}

/// Stage mode for Untrim Options (`untrim-02`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiUntrimStages {
    #[default]
    Last,
    All,
}

/// Modal option window state for Untrim (`untrim-02`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UntrimOptionsWindow {
    pub open: bool,
    pub untrim_stages: GuiUntrimStages,
    pub delete_cos_used_in_trim: bool,
    pub delete_cos_not_used_in_trim: bool,
    pub delete_cos_with_history: bool,
    pub delete_cos_with_history_enabled: bool,
}

impl Default for UntrimOptionsWindow {
    fn default() -> Self {
        Self {
            open: false,
            untrim_stages: GuiUntrimStages::Last,
            delete_cos_used_in_trim: false,
            delete_cos_not_used_in_trim: false,
            delete_cos_with_history: false,
            delete_cos_with_history_enabled: false,
        }
    }
}

impl UntrimOptionsWindow {
    pub const TITLE: &'static str = "Untrim Options";

    pub fn open_default() -> Self {
        Self {
            open: true,
            ..Self::default()
        }
    }

    pub fn reset(&mut self) {
        let was_open = self.open;
        *self = Self::default();
        self.open = was_open;
    }

    pub fn title(&self) -> &'static str {
        Self::TITLE
    }

    pub fn buttons(&self) -> &'static [&'static str] {
        &SURFACING_OPTION_BUTTONS
    }
}

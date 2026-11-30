// SPDX-License-Identifier: GPL-2.0-only
//! Public GUI contract types for the View > Visibility panel and Inspect > Zebra analysis.

/// User preference for the stale Center of Gravity update confirmation modal.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiCogPromptMode {
    #[default]
    AlwaysPrompt,
    AlwaysUpdate,
    NeverUpdate,
}

impl GuiCogPromptMode {
    /// Ordered options shown in the Center of Gravity modal's message preference selector.
    pub const ALL: [Self; 3] = [Self::AlwaysPrompt, Self::AlwaysUpdate, Self::NeverUpdate];

    /// Display text for the message preference selector; example: `GuiCogPromptMode::AlwaysPrompt.label()`.
    pub fn label(self) -> &'static str {
        match self {
            Self::AlwaysPrompt => "Always prompt",
            Self::AlwaysUpdate => "Don't prompt again (always update)",
            Self::NeverUpdate => "Don't prompt again (never update)",
        }
    }
}

/// Projected 3D Center of Gravity triad coordinates for viewport overlay rendering.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiCogTriad {
    pub origin_world: [f64; 3],
    pub x_tip_world: [f64; 3],
    pub y_tip_world: [f64; 3],
    pub z_tip_world: [f64; 3],
    pub origin_pixel: Option<[i32; 2]>,
    pub x_pixel: Option<[i32; 2]>,
    pub y_pixel: Option<[i32; 2]>,
    pub z_pixel: Option<[i32; 2]>,
}

/// One analysis entry shown under the Model Browser `Analysis` folder.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiBrowserAnalysis {
    pub id: u64,
    pub name: String,
    pub visible: bool,
}

/// Active document state for the View > Visibility panel controls.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GuiViewVisibilityState {
    pub cog_visible: bool,
    pub cog_up_to_date: bool,
    pub cog_prompt_mode: GuiCogPromptMode,
    pub cog_triad: Option<GuiCogTriad>,
    pub analysis_available: bool,
    pub analysis_visible: bool,
    pub mate_glyphs_visible: bool,
    pub visible_mate_glyph_count: usize,
    pub slice_graphics_active: bool,
}

/// Shell actions dispatched by View > Visibility and Inspect > Analysis commands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuiViewVisibilityAction {
    ToggleCenterOfGravity,
    ConfirmCenterOfGravityUpdate { prompt_mode: GuiCogPromptMode },
    CreateZebraAnalysis,
    ToggleAnalysis,
    SetAnalysisVisible { id: u64, visible: bool },
    ToggleMateGlyphs,
    ToggleSliceGraphics,
}

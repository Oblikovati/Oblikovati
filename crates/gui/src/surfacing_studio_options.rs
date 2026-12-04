// SPDX-License-Identifier: GPL-2.0-only
//! Typed Class-A surfacing locator and deformation rig option-window / toolbox models
//! (M49 Step 9C, #4256, #4259, #4260, #4261).

use super::SURFACING_OPTION_BUTTONS;

/// Observed prompt for Curve to Curve Deviation (`curve-to-curve-deviation-02`).
pub const CURVE_TO_CURVE_DEVIATION_PROMPT: &str = "Select a curve to measure from, or Shift+LMB to add a deviation locator to an active locator, or pick another locator.";

/// Observed prompt for Lattice Rig (`lattice-rig-02`).
pub const LATTICE_RIG_PROMPT: &str =
    "Select geometry (Accept Targets) to add selected geometry as targets of Lattice Rig.";

/// Viewport confirmation button for deformation rig toolboxes (`lattice-rig-02`, `bend-rig-02`).
pub const RIG_VIEWPORT_ACCEPT_BUTTON: &str = "Accept Targets";

/// Length measurement mode shared by Distance Options and Curve to Curve Deviation.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiMeasureLengthMode {
    #[default]
    True,
    Projected,
}

/// Modal option window state for Measure Distance (`measure-distance-02`).
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct DistanceOptionsWindow {
    pub open: bool,
    pub length_mode: GuiMeasureLengthMode,
    pub show_prefix: bool,
}

impl DistanceOptionsWindow {
    pub const TITLE: &'static str = "Distance Options";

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

/// Palette option window state for Curve to Curve Deviation (`curve-to-curve-deviation-02`).
#[derive(Clone, Debug, PartialEq)]
pub struct CurveToCurveDeviationWindow {
    pub open: bool,
    pub length_mode: GuiMeasureLengthMode,
    pub show_min: bool,
    pub show_mean: bool,
    pub show_max: bool,
    pub show_comb: bool,
    pub modify_range: bool,
    pub range_start: f64,
    pub range_end: f64,
    pub range_inputs_enabled: bool,
    pub chain_select: bool,
    pub connect: bool,
    pub connect_enabled: bool,
    pub continuity_choices: [&'static str; 3],
    pub continuity_enabled: bool,
}

impl Default for CurveToCurveDeviationWindow {
    fn default() -> Self {
        Self {
            open: false,
            length_mode: GuiMeasureLengthMode::True,
            show_min: true,
            show_mean: false,
            show_max: true,
            show_comb: true,
            modify_range: true,
            range_start: 0.0,
            range_end: 1.0,
            range_inputs_enabled: false,
            chain_select: false,
            connect: false,
            connect_enabled: false,
            continuity_choices: ["G0", "G1", "G2"],
            continuity_enabled: false,
        }
    }
}

impl CurveToCurveDeviationWindow {
    pub const TITLE: &'static str = "Curve to Curve Deviation";

    pub fn open_default() -> Self {
        Self {
            open: true,
            ..Self::default()
        }
    }

    pub fn title(&self) -> &'static str {
        Self::TITLE
    }

    pub fn prompt(&self) -> &'static str {
        CURVE_TO_CURVE_DEVIATION_PROMPT
    }
}

/// Floating toolbox state for Lattice Rig (`lattice-rig-02`).
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct LatticeRigToolbox {
    pub open: bool,
    pub has_rig: bool,
    pub engaged: bool,
    pub stays_open_floating: bool,
}

impl LatticeRigToolbox {
    pub const TITLE: &'static str = "Lattice Rig Toolbox";
    pub const BUTTONS: [&'static str; 9] = [
        "Lattice", "engage", "split", "delete", "pivot", "clear", "revert", "commit", "pmask",
    ];

    pub fn open_default() -> Self {
        Self {
            open: true,
            has_rig: false,
            engaged: false,
            stays_open_floating: true,
        }
    }

    pub fn title(&self) -> &'static str {
        Self::TITLE
    }

    pub fn buttons(&self) -> &'static [&'static str] {
        &Self::BUTTONS
    }

    pub fn enabled_buttons(&self) -> Vec<&'static str> {
        if self.has_rig {
            Self::BUTTONS.to_vec()
        } else {
            vec!["Lattice", "pmask"]
        }
    }

    pub fn viewport_button(&self) -> &'static str {
        RIG_VIEWPORT_ACCEPT_BUTTON
    }

    pub fn prompt(&self) -> &'static str {
        LATTICE_RIG_PROMPT
    }
}

/// Floating toolbox state for Bend Rig (`bend-rig-02`).
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct BendRigToolbox {
    pub open: bool,
    pub has_rig: bool,
    pub stays_open_floating: bool,
}

impl BendRigToolbox {
    pub const TITLE: &'static str = "Bend Rig Toolbox";
    pub const BUTTONS: [&'static str; 5] = ["Bend", "axisLi", "revert", "commit", "pmask"];

    pub fn open_default() -> Self {
        Self {
            open: true,
            has_rig: false,
            stays_open_floating: true,
        }
    }

    pub fn title(&self) -> &'static str {
        Self::TITLE
    }

    pub fn buttons(&self) -> &'static [&'static str] {
        &Self::BUTTONS
    }

    pub fn enabled_buttons(&self) -> Vec<&'static str> {
        if self.has_rig {
            Self::BUTTONS.to_vec()
        } else {
            vec!["Bend", "pmask"]
        }
    }

    pub fn viewport_button(&self) -> &'static str {
        RIG_VIEWPORT_ACCEPT_BUTTON
    }
}

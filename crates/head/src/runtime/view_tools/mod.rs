// SPDX-License-Identifier: GPL-2.0-only
//! The tools that change the view: one table, one way to type numbers, and one way to drag (#4405).
//!
//! Each tool is a row of [`TOOLS`]. It takes numbers from the Command Window and a drag in the view,
//! and it stays until Escape or until another tool starts. The document does not change.

mod angles;
mod drag;
mod form;
pub(super) mod grid;
pub(super) mod optics;
mod true_scale;
mod typed;

use super::DesktopRuntime;
use oblikovati_workspace::{CameraState, DocumentFiles};
use optics::{PROPORTIONAL, read_scales, valid_planes};
pub(super) use typed::TypedNumbers;

const TOGGLE_SCALES: &str = "View.ToggleNonProportional";
const TOGGLE_NAME: &str = "Toggle Non Proportional View";
const MM_PER_CM: f64 = 10.0;

/// What a tool changes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Change {
    Track,
    Dolly,
    /// The angles from the center of interest, from the present ones.
    Tumble,
    Twist,
    YawPitch,
    /// The angles from the center of interest.
    AzimuthElevation,
    Scales,
    Planes,
    /// The scale of the display, and not the view.
    Display,
    /// The grid of the part view, and not the camera.
    Grid,
}

impl Change {
    /// Without a drag of the tool, the left button selects as usual.
    const fn has_drag(self) -> bool {
        !matches!(self, Self::Scales | Self::Display | Self::Grid)
    }

    /// The angles of an orthographic view are not a property of a camera.
    const fn needs_perspective(self) -> bool {
        matches!(
            self,
            Self::Tumble | Self::Twist | Self::YawPitch | Self::AzimuthElevation
        )
    }

    /// The tool shows a form with the numbers of the camera.
    const fn has_camera_form(self) -> bool {
        matches!(self, Self::Twist | Self::YawPitch | Self::AzimuthElevation)
    }
}

/// A tool of the view.
#[derive(Debug, PartialEq, Eq)]
struct ViewTool {
    command: &'static str,
    name: &'static str,
    prompt: &'static str,
    change: Change,
}

const TOOLS: [ViewTool; 10] = [
    ViewTool {
        command: "View.Track",
        name: "Track",
        prompt: "Enter tracking amounts (right, up) (ABS):",
        change: Change::Track,
    },
    ViewTool {
        command: "View.Dolly",
        name: "Dolly",
        prompt: "Use mouse to dolly (drag left = OUT, drag right = IN) or enter dolly OUT factor:",
        change: Change::Dolly,
    },
    ViewTool {
        command: "View.Tumble",
        name: "Tumble",
        prompt: "Use mouse to tumble or enter angles (azimuth, elevation) (REL):",
        change: Change::Tumble,
    },
    ViewTool {
        command: "View.Twist",
        name: "Twist",
        prompt: "Use mouse to twist or enter twist angle (ABS):",
        change: Change::Twist,
    },
    ViewTool {
        command: "View.YawPitch",
        name: "Yaw/Pitch",
        prompt: "Use mouse to turn the camera or enter angles (yaw, pitch) (ABS):",
        change: Change::YawPitch,
    },
    ViewTool {
        command: "View.AzimuthElevation",
        name: "Azimuth/Elevation",
        prompt: "Use mouse to orbit or enter angles (azimuth, elevation) (ABS):",
        change: Change::AzimuthElevation,
    },
    ViewTool {
        command: "View.NonProportional",
        name: "Set Non Proportional View",
        prompt: "Enter window SCALES (horiz, vert) (ABS):",
        change: Change::Scales,
    },
    ViewTool {
        command: "View.ClippingPlanes",
        name: "Adjust Clipping Plane",
        prompt: "Drag up to move the near plane away, or enter distances (near, far) (ABS):",
        change: Change::Planes,
    },
    ViewTool {
        command: true_scale::CALIBRATION,
        name: "Calibrate 1:1",
        prompt: "Measure the length of the displayed line and enter it into the Displayed Length field.",
        change: Change::Display,
    },
    ViewTool {
        command: "View.GridPreset",
        name: "Grid Preset",
        prompt: "Set the lines of the grid, or enter the grid spacing (ABS):",
        change: Change::Grid,
    },
];

impl ViewTool {
    fn refusal(&self) -> String {
        let name = self.name;
        format!("{name}: not available in orthographic window. It needs a perspective view.")
    }
}

/// The running tool, and the scale of the display.
#[derive(Default)]
pub(super) struct ViewTools {
    tool: Option<&'static ViewTool>,
    /// The camera at the start of the tool, from which the typed yaw and pitch are.
    start: CameraState,
    last_drag: Option<[i32; 2]>,
    true_scale: true_scale::TrueScale,
    /// The grid of each part view; `None` shows no grid.
    grid: Option<grid::GridPreset>,
    /// The windows that have another grid in this session.
    window_grids: std::collections::BTreeMap<u64, grid::GridPreset>,
}

impl ViewTools {
    pub(super) fn stop(&mut self) {
        self.tool = None;
        self.last_drag = None;
    }

    /// The numbers of a line for the running tool; `None` when the line is a command.
    pub(super) fn typed(&self, line: &str) -> Option<TypedNumbers> {
        self.tool.and_then(|_| TypedNumbers::read(line))
    }
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Run a command of this module; `false` when `command` is another command.
    pub(super) fn try_view_tool_command(&mut self, command: &str) -> Result<bool, String> {
        match command {
            TOGGLE_SCALES => self.toggle_scales(),
            true_scale::TOGGLE => self.toggle_true_scale(),
            _ => return self.try_start_view_tool(command),
        }
        Ok(true)
    }

    fn try_start_view_tool(&mut self, command: &str) -> Result<bool, String> {
        let Some(tool) = TOOLS.iter().find(|tool| tool.command == command) else {
            return Ok(false);
        };
        if self.workspace.active_document_id().is_none() {
            return Err(format!("{}: expected an open document", tool.name));
        }
        self.start_view_tool(tool);
        Ok(true)
    }

    fn start_view_tool(&mut self, tool: &'static ViewTool) {
        self.dismiss_all_domain_panels(true);
        self.shell.close_property_panel();
        let start = self.workspace.camera().clone();
        self.frame.view_tools.start = start;
        self.frame.view_tools.tool = Some(tool);
        self.show_view_form(tool);
        self.status_message = match self.refused_by_window(tool) {
            Some(reason) => reason,
            None => self.camera_tool_prompt(tool),
        };
    }

    /// The request of the tool. The clipping planes are not in the picture, thus it tells them.
    fn camera_tool_prompt(&self, tool: &ViewTool) -> String {
        let ViewTool { name, prompt, .. } = tool;
        if tool.change != Change::Planes {
            return format!("{name}: {prompt}");
        }
        let [near, far] = self
            .shown_planes()
            .map(|distance| length_text(distance * MM_PER_CM));
        format!("{name}: near {near} mm, far {far} mm. {prompt}")
    }

    fn refused_by_window(&self, tool: &ViewTool) -> Option<String> {
        let is_flat = self.workspace.camera().orthographic;
        (tool.change.needs_perspective() && is_flat).then(|| tool.refusal())
    }

    /// Change the view by the typed numbers, as one entry of the view history.
    pub(super) fn type_in_view_tool(&mut self, typed: &TypedNumbers) -> Result<(), String> {
        let tool = self.frame.view_tools.tool;
        let tool = tool.ok_or("expected a running tool of the view, got none")?;
        if let Some(reason) = self.refused_by_window(tool) {
            return Err(reason);
        }
        self.type_numbers(tool.change, typed)
            .map_err(|reason| format!("{}: {reason}", tool.name))?;
        self.show_view_form(tool);
        self.status_message = self.camera_tool_prompt(tool);
        Ok(())
    }

    fn type_numbers(&mut self, change: Change, typed: &TypedNumbers) -> Result<(), String> {
        match change {
            Change::Scales => self.type_scales(typed),
            Change::Planes => self.type_planes(typed),
            Change::Display => typed
                .over([0.0])
                .and_then(|[displayed]| self.calibrate_display(displayed)),
            Change::Grid => typed
                .over([0.0])
                .and_then(|[spacing]| self.type_grid_spacing(spacing)),
            change => self.type_camera(change, typed),
        }
    }

    fn type_camera(&mut self, change: Change, typed: &TypedNumbers) -> Result<(), String> {
        let start = &self.frame.view_tools.start;
        let next = typed_camera(change, [start, self.workspace.camera()], typed)?;
        self.remember_view();
        self.show_view(next);
        Ok(())
    }

    fn type_scales(&mut self, typed: &TypedNumbers) -> Result<(), String> {
        if !self.workspace.camera().orthographic {
            return Err("orthographic only".into());
        }
        let mut scales = read_scales(&typed.numbers)?;
        if typed.is_relative {
            let present = self.workspace.camera().optics.scales;
            let present = present.unwrap_or(PROPORTIONAL);
            scales = read_scales(&[scales[0] * present[0], scales[1] * present[1]])?;
        }
        self.change_scales(Some(scales), Some(scales));
        Ok(())
    }

    fn type_planes(&mut self, typed: &TypedNumbers) -> Result<(), String> {
        let present = self.shown_planes().map(|distance| distance * MM_PER_CM);
        let planes = typed.over(present)?;
        self.remember_view();
        self.set_planes(planes.map(|distance| distance / MM_PER_CM));
        Ok(())
    }

    fn set_planes(&mut self, planes: [f64; 2]) {
        self.workspace.camera_mut().optics.planes = Some(valid_planes(planes));
        self.sync_camera_from_workspace();
    }

    /// The distances of the near and the far plane in centimeters.
    fn shown_planes(&self) -> [f64; 2] {
        [self.current_camera.near, self.current_camera.far]
    }

    fn toggle_scales(&mut self) {
        let optics = self.workspace.camera().optics;
        let next = match (optics.scales, optics.kept_scales) {
            (Some(_), _) => None,
            (None, Some(kept)) => Some(kept),
            (None, None) => {
                self.status_message = format!("{TOGGLE_NAME}: no scale set");
                return;
            }
        };
        self.change_scales(next, optics.kept_scales);
        self.status_message = match next {
            Some([across, up]) => format!("{TOGGLE_NAME}: horizontal {across}, vertical {up}"),
            None => format!("{TOGGLE_NAME}: proportional"),
        };
    }

    /// How many times larger the window shows the two directions than the camera tells.
    pub(super) fn window_scales(&self) -> [f64; 2] {
        optics::shown_scales(self.workspace.camera())
    }

    /// Change the scales of the window as one entry of the view history.
    fn change_scales(&mut self, scales: Option<[f64; 2]>, kept_scales: Option<[f64; 2]>) {
        self.remember_view();
        let optics = &mut self.workspace.camera_mut().optics;
        (optics.scales, optics.kept_scales) = (scales, kept_scales);
        self.sync_camera_from_workspace();
    }
}

/// A distance with not more digits than it needs.
fn length_text(length: f64) -> String {
    let text = format!("{length:.4}");
    text.trim_end_matches('0').trim_end_matches('.').to_owned()
}

/// The camera after the numbers: `start` is the camera at the start of the tool.
fn typed_camera(
    change: Change,
    [start, now]: [&CameraState; 2],
    typed: &TypedNumbers,
) -> Result<CameraState, String> {
    Ok(match change {
        Change::Track => {
            let amounts = typed.over([0.0; 2])?;
            angles::tracked(now, amounts.map(|amount| amount / MM_PER_CM))
        }
        Change::Dolly => angles::dollied(now, dolly_factor(typed)?),
        Change::YawPitch if typed.is_relative => angles::yawed(now, typed.over([0.0; 2])?),
        Change::YawPitch => angles::yawed(start, typed.over([0.0; 2])?),
        Change::Twist => {
            let twist = angles::twist_of(now).ok_or_else(|| no_direction(now))?;
            angles::twisted(now, typed.over([twist])?[0])
        }
        _ => around_center(now, typed, change == Change::Tumble)?,
    })
}

fn no_direction(camera: &CameraState) -> String {
    format!("{camera:?}: expected an eye away from the center of interest")
}

/// The eye at the typed angles from the center of interest.
fn around_center(
    now: &CameraState,
    typed: &TypedNumbers,
    from_present: bool,
) -> Result<CameraState, String> {
    let present = angles::angles_of(now).ok_or_else(|| no_direction(now))?;
    let typed = TypedNumbers {
        is_relative: typed.is_relative || from_present,
        ..typed.clone()
    };
    Ok(angles::at_angles(now, typed.over(present)?))
}

fn dolly_factor(typed: &TypedNumbers) -> Result<f64, String> {
    let [factor] = typed.over([1.0])?;
    let factor = if typed.is_relative {
        factor - 1.0
    } else {
        factor
    };
    let is_valid = factor > 0.0;
    let message = || format!("{factor}: expected a factor larger than zero");
    is_valid.then_some(factor).ok_or_else(message)
}

#[cfg(test)]
mod tests;
